//! The presence engine: decides what Discord shows and when it is sent.
//!
//! Every event updates the state, [`decide`] picks the source, and one publish
//! step applies Discord's rate limit. Two deadlines replace timers: a new window
//! has to settle, and an update may have to wait.

use std::collections::HashMap;
use std::sync::Arc;

use log::{debug, info};
use tokio::sync::mpsc::Receiver;
use tokio::time::{interval, sleep_until, Duration, Instant, MissedTickBehavior};

use crate::application::discord::EngineCommand;
use crate::application::events::EngineEvent;
use crate::application::ports::{DiscordApp, EngineLookups, UiEvent};
use crate::application::state::{AppState, ClaudeSessions};
use crate::domain::application_id::is_built_in;
use crate::domain::catalog::AppCatalog;
use crate::domain::claude_code::{ClaudeHookPayload, ClaudeSessionTracker};
use crate::domain::decision::{decide, Source, WindowState};
use crate::domain::presence::{PresenceData, PriorityInfo};
use crate::domain::window_presence::*;

/// Discord accepts one update per 15 seconds.
const MIN_UPDATE_INTERVAL: Duration = Duration::from_secs(15);
const TICK: Duration = Duration::from_secs(1);
const MAX_CACHED_APPS: usize = 64;

pub struct PresenceEngine<L> {
    state: AppState,
    catalog: Arc<AppCatalog>,
    lookups: L,
    /// The wall clock, in seconds since the Unix epoch.
    clock: fn() -> i64,

    window: Option<WindowSnapshot>,
    sessions: ClaudeSessionTracker,
    is_idle: bool,
    is_playing: bool,
    source: Source,

    /// The presence that is shown, and the application it is shown with. No
    /// application means that nothing is shown.
    shown: PresenceData,
    shown_with: Option<u64>,
    has_shown: bool,

    /// When the current window has been current long enough.
    settled_at: Option<Instant>,
    /// The next update, and when Discord accepts it.
    waiting: Option<(Instant, Option<u64>, PresenceData)>,
    last_sent: Option<Instant>,

    /// The editor workspace that is timed, and since when.
    editor_timer: Option<(String, i64)>,
    /// Set after idle: the elapsed time starts again.
    restart_timer: bool,
    discord_apps: HashMap<u64, DiscordApp>,
}

/// Resolves at the deadline, or never without one.
async fn reached(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

impl<L: EngineLookups> PresenceEngine<L> {
    pub fn new(state: AppState, catalog: Arc<AppCatalog>, lookups: L, clock: fn() -> i64) -> Self {
        Self {
            state,
            catalog,
            lookups,
            clock,
            window: None,
            sessions: ClaudeSessionTracker::new(),
            is_idle: false,
            is_playing: false,
            source: Source::Default,
            shown: PresenceData::default_at(clock()),
            shown_with: None,
            has_shown: false,
            settled_at: None,
            waiting: None,
            last_sent: None,
            editor_timer: None,
            restart_timer: false,
            discord_apps: HashMap::new(),
        }
    }

    pub async fn run(mut self, mut events: Receiver<EngineEvent>) {
        info!("Presence Engine started");
        let mut tick = interval(TICK);
        tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
        self.sync_state();
        loop {
            tokio::select! {
                _ = tick.tick() => self.on_tick().await,
                Some(event) = events.recv() => self.on_event(event).await,
                () = reached(self.settled_at) => {
                    self.settled_at = None;
                    self.refresh().await;
                }
                () = reached(self.waiting.as_ref().map(|(at, ..)| *at)) => {
                    if let Some((_, client_id, presence)) = self.waiting.take() {
                        self.commit(client_id, presence);
                    }
                }
            }
        }
    }

    async fn on_event(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::WindowChanged(window) => self.on_window(window).await,
            EngineEvent::IdleChanged { idle, idle_minutes } => {
                self.on_idle(idle, idle_minutes).await;
            }
            EngineEvent::GameChanged { playing } => self.on_game(playing).await,
            EngineEvent::ClaudeCodeEvent(payload) => self.on_hook(&payload).await,
            EngineEvent::SelectClaudeCodeSession(session_id) => {
                debug!(
                    "Claude Code session pin updated: {}",
                    session_id.as_deref().unwrap_or("auto")
                );
                if self.sessions.select_session(session_id) {
                    self.on_sessions_changed().await;
                }
            }
            EngineEvent::ClaudeCodeDisconnected => {
                self.sessions.clear();
                self.on_sessions_changed().await;
            }
            EngineEvent::SharedApplicationIdChanged => {
                // Another application is another Discord client, with its own limit.
                self.waiting = None;
                self.last_sent = None;
                self.settled_at = None;
                self.refresh().await;
                // An app with its own application keeps its client.
                let has_shared = self.state.settings().shared_client_id().is_some();
                if !has_shared && self.shown_with.is_none() {
                    self.state.discord.send(EngineCommand::StopClient);
                }
            }
            EngineEvent::ConfigChanged => self.on_config_changed().await,
        }
    }

    async fn on_tick(&mut self) {
        let timeout = i64::from(self.state.settings().claude_code_timeout_minutes) * 60;
        if self.sessions.prune_expired((self.clock)(), timeout) {
            self.on_sessions_changed().await;
        }
        self.sync_state();
    }

    async fn on_window(&mut self, window: WindowSnapshot) {
        self.window = Some(window.without_placeholder_title());
        if self.claude_code_outranks() {
            if self.source != Source::ClaudeCode {
                self.follow_sessions().await;
            }
            return;
        }
        self.time_editor();
        // An update of a session that is no longer shown must not hold up the window.
        if self.source == Source::ClaudeCode {
            self.waiting = None;
        }
        match self.choose() {
            Source::Idle | Source::Game => {}
            Source::Nothing => self.clear(),
            _ => self.settle().await,
        }
    }

    /// Shows the current window once it has stayed for the delay.
    async fn settle(&mut self) {
        // Looks up the app's Discord name now: after the delay a slow answer would
        // publish an app the user may have left.
        let _ = self.window_presence().await;
        let delay = self.state.settings().settle_delay_seconds;
        debug!("Settling {} ({delay}s)", self.window_label());
        self.settled_at = Some(Instant::now() + Duration::from_secs(delay));
    }

    async fn on_game(&mut self, playing: bool) {
        if playing {
            info!("A game is running → Discord shows it, nothing is sent until it closes");
        } else {
            info!("The game closed → restoring presence");
        }
        self.is_playing = playing;
        self.editor_timer = None;
        match self.choose() {
            Source::Window => self.settle().await,
            _ => self.refresh().await,
        }
        self.sync_state();
    }

    async fn on_idle(&mut self, idle: bool, idle_minutes: u32) {
        let settings = self.state.settings();
        if !idle {
            self.resume().await;
        } else if settings.idle_enabled
            && idle_minutes >= settings.idle_threshold_minutes
            && !self.is_idle
        {
            info!("Idle after {idle_minutes}m → \"{}\"", settings.idle_message);
            self.is_idle = true;
            self.settled_at = None;
            self.refresh().await;
        }
    }

    /// Shows what is current now, not what was shown before, with a new timer.
    async fn resume(&mut self) {
        if self.is_idle {
            info!("Activity resumed → restoring presence");
            self.is_idle = false;
            self.editor_timer = None;
            self.restart_timer = true;
            self.refresh().await;
            self.restart_timer = false;
        }
    }

    async fn on_hook(&mut self, payload: &ClaudeHookPayload) {
        if !self.state.settings().claude_code_enabled
            || !self.sessions.apply_event(payload, (self.clock)())
        {
            return;
        }
        let id = payload.normalized_session_id();
        let files = self
            .sessions
            .get_session(&id)
            .map(|session| (session.transcript_path.clone(), session.cwd.clone()))
            .filter(|(transcript, cwd)| transcript.is_some() || cwd.is_some());
        if let Some((transcript, cwd)) = files {
            if let Some(metadata) = self.lookups.claude_metadata(transcript, cwd).await {
                self.sessions.apply_metadata(&id, &metadata);
            }
        }
        self.on_sessions_changed().await;
    }

    async fn on_sessions_changed(&mut self) {
        let show_title = self.state.settings().claude_code_show_chat_title;
        let sessions = ClaudeSessions::from_tracker(&self.sessions, show_title);
        if self.state.set_claude_sessions(sessions) {
            self.state.notify_claude_code();
        }
        self.follow_sessions().await;
    }

    /// Shows a session that outranks the window, or the window once it does not.
    /// A window that is still settling is left alone.
    async fn follow_sessions(&mut self) {
        let was_shown = self.source == Source::ClaudeCode;
        let source = self.choose();
        if matches!(source, Source::Idle | Source::Game)
            || !(was_shown || source == Source::ClaudeCode)
        {
            return;
        }
        match (was_shown, source == Source::ClaudeCode) {
            (false, _) => info!("Claude Code took precedence over {}", self.window_label()),
            (true, false) => info!("Claude Code ended → restoring window presence"),
            _ => {}
        }
        self.settled_at = None;
        self.refresh().await;
    }

    async fn on_config_changed(&mut self) {
        let settings = self.state.settings();
        if !settings.claude_code_enabled && self.sessions.clear() {
            self.on_sessions_changed().await;
        }
        // Sharing was turned on: what is current now goes out, whatever was sent
        // before sharing went off.
        let is_unsent =
            settings.global_enabled && self.shown_with.is_some() && !self.state.is_sent();
        if is_unsent {
            self.last_sent = None;
        }
        if !self.is_idle {
            self.settled_at = None;
            self.refresh().await;
        } else if !settings.idle_enabled {
            self.resume().await;
        }
        if let Some(client_id) = self
            .shown_with
            .filter(|_| is_unsent && !self.state.is_sent())
        {
            if self.state.send_presence(client_id, &self.shown) {
                self.last_sent = Some(Instant::now());
            }
        }
    }

    // Deciding

    fn claude_code_outranks(&self) -> bool {
        let settings = self.state.settings();
        settings.claude_code_enabled
            && self.sessions.active_session().is_some()
            && session_outranks_window(
                self.window.as_ref(),
                &self.state.rules(),
                &self.catalog,
                settings.priority_mode_enabled,
            )
    }

    /// Picks the source and tells the Now view when an app is shown instead of
    /// the focused one.
    fn choose(&mut self) -> Source {
        let rules = self.state.rules();
        let share_titles = self.state.settings().share_window_titles;
        let window = match &self.window {
            None => WindowState::Unknown,
            Some(window) => match window_view(window, &rules, &self.catalog, share_titles) {
                Some(_) => WindowState::Shown,
                None => WindowState::Hidden,
            },
        };
        self.source = decide(
            self.is_playing,
            self.is_idle,
            self.claude_code_outranks(),
            window,
        );

        let note = match (self.source, &self.window) {
            (Source::Window | Source::Nothing, Some(window)) => PriorityInfo {
                active: window.is_prioritized,
                prioritized_app: window
                    .is_prioritized
                    .then(|| resolve_window_effective_name(window, &rules, &self.catalog)),
                foreground_app: window.foreground_app.clone(),
            },
            (Source::ClaudeCode | Source::Game, _) => PriorityInfo::default(),
            _ => return self.source,
        };
        // Sent every time: the Now view may have started listening only now.
        self.state.notify(UiEvent::PriorityInfo(note));
        self.source
    }

    fn window_label(&self) -> String {
        self.window
            .as_ref()
            .map_or("Unknown".to_string(), |window| {
                resolve_window_label(window, &self.state.rules(), &self.catalog)
            })
    }

    /// Keeps the timer of an editor workspace, or ends it for any other window.
    fn time_editor(&mut self) {
        let rules = self.state.rules();
        let Some(view) = self
            .window
            .as_ref()
            .and_then(|window| window_view(window, &rules, &self.catalog, false))
        else {
            return;
        };
        let workspace = view.editor_workspace();
        if self.editor_timer.as_ref().map(|(timed, _)| timed) != workspace.as_ref() {
            self.editor_timer = workspace.map(|workspace| (workspace, (self.clock)()));
        }
    }

    // Publishing

    /// Shows the current source now, within the rate limit.
    async fn refresh(&mut self) {
        let settings = self.state.settings();
        let shared = settings.shared_client_id();
        let now = (self.clock)();
        let (client_id, presence) = match self.choose() {
            Source::Game if !self.has_output() => return,
            Source::Game | Source::Nothing => return self.clear(),
            Source::Idle => (shared, idle_presence(&settings.idle_message, now)),
            // Before an app is seen there is nothing to say; it only replaces what
            // is shown.
            Source::Default if self.shown_with.is_none() => return,
            Source::Default => (shared, PresenceData::default_at(now)),
            Source::ClaudeCode => {
                let Some(session) = self.sessions.active_session() else {
                    return;
                };
                let count = self.sessions.active_count();
                let show_title = settings.claude_code_show_chat_title;
                (
                    shared,
                    build_claude_code_presence(session, count, show_title),
                )
            }
            Source::Window => match self.window_presence().await {
                Some(shown) => shown,
                None => return self.clear(),
            },
        };
        self.publish(client_id, presence);
    }

    async fn window_presence(&mut self) -> Option<(Option<u64>, PresenceData)> {
        self.time_editor();
        let settings = self.state.settings();
        let rules = self.state.rules();
        let catalog = Arc::clone(&self.catalog);
        let window = self.window.clone()?;
        let view = window_view(&window, &rules, &catalog, settings.share_window_titles)?;
        let client_id = view.own_client_id().or(settings.shared_client_id());
        let (name, icon) = match client_id {
            Some(client_id) => self.discord_app(client_id).await,
            None => (None, None),
        };
        let started_at = self.editor_timer.as_ref().map_or(0, |(_, since)| *since);
        let is_built_in = is_built_in(client_id);
        Some((
            client_id,
            view.presence(&catalog, name, icon, is_built_in, started_at),
        ))
    }

    /// Name and icon URL of an application registered with Discord.
    async fn discord_app(&mut self, client_id: u64) -> (Option<String>, Option<String>) {
        if !self.discord_apps.contains_key(&client_id) {
            if self.discord_apps.len() >= MAX_CACHED_APPS {
                self.discord_apps.clear();
            }
            let app = self.lookups.discord_app(client_id).await;
            self.discord_apps.insert(client_id, app.unwrap_or_default());
        }
        let (name, icon) = &self.discord_apps[&client_id];
        (
            (!name.is_empty()).then(|| name.clone()),
            (!icon.is_empty()).then(|| {
                format!("https://cdn.discordapp.com/app-icons/{client_id}/{icon}.png?size=128")
            }),
        )
    }

    /// Shows a presence now, or keeps it until Discord accepts the next update.
    fn publish(&mut self, client_id: Option<u64>, mut presence: PresenceData) {
        let app_name = client_id
            .and_then(|id| self.discord_apps.get(&id))
            .map(|(name, _)| name.as_str());
        prepare_for_discord(
            &self.catalog,
            is_built_in(client_id),
            app_name,
            &mut presence,
        );
        if self.restart_timer && presence.timestamp == 0 {
            presence.timestamp = (self.clock)();
        }
        if self.waiting.is_none() && self.is_shown(client_id, &presence) {
            return;
        }

        let settings = self.state.settings();
        // Without sharing nothing is sent, so there is no limit to respect.
        if let Some(last_sent) = self.last_sent.filter(|_| settings.global_enabled) {
            let pause = Duration::from_secs(settings.debounce_seconds).max(MIN_UPDATE_INTERVAL);
            let free_at = last_sent + pause;
            if Instant::now() < free_at {
                debug!(
                    "Rate-limited: queuing {} in {:.1}s ({})",
                    presence_app_label(&presence),
                    (free_at - Instant::now()).as_secs_f64(),
                    format_presence_summary(&presence)
                );
                self.waiting = Some((free_at, client_id, presence));
                return;
            }
        }
        self.waiting = None;
        self.commit(client_id, presence);
    }

    fn is_shown(&self, client_id: Option<u64>, presence: &PresenceData) -> bool {
        client_id == self.shown_with && same_visible_content(presence, &self.shown)
    }

    fn commit(&mut self, client_id: Option<u64>, mut presence: PresenceData) {
        if self.is_shown(client_id, &presence) {
            return;
        }
        presence.timestamp = resolve_timestamp(
            self.shown_with,
            self.shown.timestamp,
            client_id,
            presence.timestamp,
            (self.clock)(),
        );

        let previous = std::mem::replace(&mut self.shown, presence);
        match client_id {
            Some(client_id) => {
                if self.state.send_presence(client_id, &self.shown) {
                    self.last_sent = Some(Instant::now());
                }
            }
            // Also after a clear, which leaves the client connected.
            None => self.state.discord.send(EngineCommand::StopClient),
        }
        self.shown_with = client_id;
        self.log_change(&previous);
        self.sync_state();
    }

    /// Whether something is shown or about to be.
    fn has_output(&self) -> bool {
        self.shown_with.is_some() || self.settled_at.is_some() || self.waiting.is_some()
    }

    /// Clears the activity at once, whatever is settling or waiting.
    fn clear(&mut self) {
        info!("Clearing presence (no active app)");
        self.settled_at = None;
        self.waiting = None;
        self.state.discord.send(EngineCommand::ClearActivity);
        self.shown = PresenceData::default_at((self.clock)());
        self.shown_with = None;
        self.sync_state();
    }

    fn log_change(&mut self, previous: &PresenceData) {
        let label = presence_app_label(&self.shown);
        let summary = format_presence_summary(&self.shown);
        let paused = if self.state.settings().global_enabled {
            ""
        } else {
            " (sharing paused)"
        };
        let previous = presence_app_label(previous);
        if !self.has_shown {
            info!("Active: {label} | {summary}{paused}");
        } else if previous != label {
            info!("Switch: {previous} → {label} | {summary}{paused}");
        } else {
            info!("Update: {label} | {summary}{paused}");
        }
        self.has_shown = true;
    }

    /// Brings the shared state, the window and the tray up to date.
    fn sync_state(&mut self) {
        let connected = self.state.discord.is_connected();
        let has_reconnected = connected && !self.state.connection().connected;
        if self.state.set_connection(connected, self.is_playing) {
            if let Some(client_id) = self.shown_with.filter(|_| has_reconnected) {
                if self.state.send_presence(client_id, &self.shown) {
                    info!(
                        "Discord reconnected → resending {}",
                        presence_app_label(&self.shown)
                    );
                }
            }
            let connection = self.state.connection();
            let state = connection.state;
            self.state.notify(UiEvent::ConnectionChanged(connection));
            self.state.notify(UiEvent::StateChanged(state));
        }
        // Before an app is seen and after a clear, friends see nothing.
        let is_blank = self.shown_with.is_none()
            && self.shown == PresenceData::default_at(self.shown.timestamp);
        self.state.set_presence((!is_blank).then_some(&self.shown));
        self.state.refresh_tray();
    }
}

#[cfg(test)]
#[path = "../../tests/unit/engine/mod.rs"]
mod tests;
