//! Runs the engine with a clock the test controls. Time is paused: waiting 15
//! seconds takes none, and nothing happens between two steps of a test.

use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc::{channel, Sender};
use tokio::time::{sleep, Instant};

use crate::application::discord::EngineCommand;
use crate::application::engine::PresenceEngine;
use crate::application::events::EngineEvent;
use crate::application::ports::{DiscordApp, EngineLookups, UiEvent};
use crate::application::state::tests::{fixture, Fixture};
use crate::domain::claude_code::{ClaudeHookPayload, ClaudeSessionMetadata, CLAUDE_CODE_RULE_ID};
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::window_presence::WindowSnapshot;
use crate::infrastructure::catalog::load_catalog;

/// The user's own Application ID in these tests; shown as `own` by `sent`.
pub(super) const OWN_ID: &str = "111111111111111111";

thread_local! {
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Seconds since the engine started, on the paused clock.
fn clock() -> i64 {
    let start = START.get().expect("the harness sets the start");
    // The timer starts at 1 because 0 means "no time given".
    1 + start.elapsed().as_secs() as i64
}

/// A shared application whose name Discord knows, unlike `OWN_ID`.
pub(super) const NAMED_ID: &str = "333333333333333333";

/// Knows two Discord applications, `7` and `NAMED_ID`, takes three seconds to
/// look up `8`, and has no session files.
struct FakeLookups;

impl EngineLookups for FakeLookups {
    async fn discord_app(&self, client_id: u64) -> Option<DiscordApp> {
        if client_id == 8 {
            sleep(Duration::from_secs(3)).await;
        }
        let is_named = client_id == 7 || client_id.to_string() == NAMED_ID;
        is_named.then(|| ("My Own App".to_string(), String::new()))
    }

    async fn claude_metadata(
        &self,
        _transcript_path: Option<String>,
        _cwd: Option<String>,
    ) -> Option<ClaudeSessionMetadata> {
        None
    }
}

pub(super) fn settings() -> Settings {
    Settings {
        use_custom_discord_application_id: true,
        discord_application_id: OWN_ID.to_string(),
        ..Default::default()
    }
}

/// A rule like the picker saves it.
pub(super) fn rule(process_name: &str, name: &str) -> AppRule {
    AppRule::new(process_name, name, "", "", "auto")
}

pub(super) fn disabled(mut rule: AppRule) -> AppRule {
    rule.enabled = false;
    rule
}

pub(super) fn claude_entry() -> AppRule {
    AppRule::new(CLAUDE_CODE_RULE_ID, "Claude Code", "Claude Code", "", "")
}

/// Firefox above Claude Code, GIMP below it, and a hidden app.
pub(super) fn rules() -> Vec<AppRule> {
    vec![
        rule("firefox.exe", "Firefox"),
        claude_entry(),
        rule("gimp.exe", "GIMP"),
        rule("krita.exe", "Krita"),
        disabled(rule("diary.exe", "Diary")),
    ]
}

pub(super) struct Harness {
    pub f: Fixture,
    engine: Sender<EngineEvent>,
}

impl Harness {
    pub async fn start() -> Self {
        Self::with(rules(), settings()).await
    }

    pub async fn with(rules: Vec<AppRule>, settings: Settings) -> Self {
        START.set(Some(Instant::now()));
        let f = fixture(rules, settings);
        f.connected.store(true, Ordering::Release);
        let (engine, events) = channel(100);
        let presence_engine = PresenceEngine::new(
            f.state.clone(),
            Arc::new(load_catalog()),
            FakeLookups,
            clock,
        );
        tokio::spawn(presence_engine.run(events));
        let harness = Self { f, engine };
        harness.pause().await;
        harness
    }

    /// Lets the engine finish what it is doing.
    async fn pause(&self) {
        sleep(Duration::from_millis(1)).await;
    }

    pub async fn send(&self, event: EngineEvent) {
        self.engine.send(event).await.expect("the engine runs");
        self.pause().await;
    }

    pub async fn wait(&self, seconds: u64) {
        sleep(Duration::from_secs(seconds)).await;
        self.pause().await;
    }

    pub async fn window(&self, process_name: &str, title: &str) {
        self.send(EngineEvent::WindowChanged(WindowSnapshot {
            process_name: process_name.to_string(),
            window_title: title.to_string(),
            ..Default::default()
        }))
        .await;
    }

    /// Shows an app and lets every timer run out, so the next update is free.
    pub async fn show(&self, process_name: &str) {
        self.window(process_name, "").await;
        self.wait(30).await;
        self.sent();
    }

    pub async fn hook(&self, event: &str) {
        self.send(EngineEvent::ClaudeCodeEvent(ClaudeHookPayload {
            session_id: "s1".to_string(),
            hook_event_name: event.to_string(),
            cwd: Some("/work/app".to_string()),
            ..Default::default()
        }))
        .await;
    }

    pub async fn idle(&self, idle_minutes: u32) {
        self.send(EngineEvent::IdleChanged {
            idle: idle_minutes > 0,
            idle_minutes,
        })
        .await;
    }

    pub async fn game(&self, playing: bool) {
        self.send(EngineEvent::GameChanged { playing }).await;
    }

    /// What the status band says: `PausedByGame`, `Connected`, …
    pub fn band(&self) -> String {
        format!("{:?}", self.f.state.connection().state)
    }

    /// Saves settings like the Settings page does.
    pub async fn change_settings(&self, change: impl FnOnce(&mut Settings)) {
        let mut next = self.f.state.settings();
        change(&mut next);
        let changed_id = next.shared_client_id() != self.f.state.settings().shared_client_id();
        self.f
            .state
            .update_settings(next)
            .expect("settings are valid");
        if changed_id {
            self.send(EngineEvent::SharedApplicationIdChanged).await;
        }
        self.send(EngineEvent::ConfigChanged).await;
    }

    pub async fn set_connected(&self, connected: bool) {
        self.f.connected.store(connected, Ordering::Release);
        self.wait(1).await;
    }

    /// What went to Discord since the last call, as `<application> <details> |
    /// <state>` or `clear`.
    pub fn sent(&self) -> Vec<String> {
        self.f
            .discord
            .try_iter()
            .map(|command| match command {
                EngineCommand::SetActivity { client_id, data } => {
                    let id = match client_id.to_string() {
                        id if id == OWN_ID => "own".to_string(),
                        id => id,
                    };
                    format!("{id} {} | {}", data.details, data.state)
                }
                EngineCommand::ClearActivity => "clear".to_string(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    /// The first line of the preview in the Now view.
    pub fn preview(&self) -> String {
        self.f.state.presence().expect("a preview").details
    }

    /// Whether the Now view says that friends see nothing.
    pub fn shows_nothing(&self) -> bool {
        self.f.state.presence().is_none()
    }

    /// Start of the elapsed time that is shown, in seconds since the engine
    /// started.
    pub fn timer(&self) -> i64 {
        self.f.state.presence().expect("a preview").timestamp - 1
    }

    /// The last "shown instead of" note: the app shown, or `none`.
    pub fn note(&self) -> String {
        let events = self.f.ui.0.lock().unwrap();
        events
            .iter()
            .rev()
            .find_map(|event| match event {
                UiEvent::PriorityInfo(info) => {
                    Some(info.prioritized_app.clone().unwrap_or("none".to_string()))
                }
                _ => None,
            })
            .unwrap_or("never sent".to_string())
    }
}
