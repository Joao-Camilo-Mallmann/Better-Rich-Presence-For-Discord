//! # Presence Engine Module
//!
//! The core brain of the application. Processes incoming events, applies priority rules,
//! handles debounce and anti-flicker, and sends updates to the Discord RPC thread.

use crate::domain::browser::{classify_browser_window, is_browser_process, WindowPrivacy};
use crate::domain::claude_code::{
    claude_code_takes_precedence, ClaudeSession, ClaudeSessionTracker, CLAUDE_CODE_CATALOG_ID,
    CLAUDE_CODE_RULE_ID,
};
use crate::domain::editor::{parse_editor_title, EditorTitleContext};
use crate::domain::language::{detect_language, language_icon_url};
use crate::domain::presence::{
    activity_name, ide_details, ide_state, is_privacy_sensitive_app, meaningful_window_title,
    resolve_large_image, resolve_small_image, rule_details, rule_has_default_text,
};
use crate::domain::title_privacy::{publishable_title, TitleSource};
use crate::models::types::{
    AppRule, AppState, ClaudeSessionSummary, EngineCommand, EngineEvent, PresenceData,
    PresenceState, PriorityInfo, Settings, BUILT_IN_CLIENT_ID, DEFAULT_CLIENT_ID,
};
use crate::models::IdeContext;
use crate::services::app_registry::{format_app_presence, AppEntry, AppRegistry};
use log::{debug, info};
use std::collections::HashMap;
use tauri::Emitter;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration, Instant};

async fn fetch_discord_app_details(client_id: u64) -> Option<(String, String)> {
    let url = format!(
        "https://discord.com/api/v9/oauth2/applications/{}/rpc",
        client_id
    );
    let client = reqwest::Client::builder()
        .user_agent("Better-Rich-Presence/0.1.0")
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?;
    let response = client.get(&url).send().await.ok()?;
    if response.status().is_success() {
        #[derive(serde::Deserialize)]
        struct DiscordAppResponse {
            name: String,
            #[serde(default)]
            icon: String,
        }
        let app: DiscordAppResponse = response.json().await.ok()?;
        Some((app.name, app.icon))
    } else {
        None
    }
}

#[derive(Debug, Clone)]
struct WindowSnapshot {
    process_name: String,
    exe_path: Option<String>,
    aliases: Vec<String>,
    window_title: String,
    is_prioritized: bool,
    foreground_app: Option<String>,
}

impl WindowSnapshot {
    /// Builds a snapshot from a detection event. Detection reports the process
    /// name as the title when it cannot read a real one; that placeholder is
    /// dropped here so nothing downstream parses it as window content.
    fn from_detection(
        process_name: String,
        exe_path: Option<String>,
        aliases: Vec<String>,
        window_title: String,
        is_prioritized: bool,
        foreground_app: Option<String>,
    ) -> Self {
        let window_title = meaningful_window_title(&process_name, &window_title).to_string();
        Self {
            process_name,
            exe_path,
            aliases,
            window_title,
            is_prioritized,
            foreground_app,
        }
    }
}

pub struct PresenceEngine {
    app_state: AppState,

    current_state: PresenceState,
    current_data: PresenceData,
    is_idle: bool,
    current_client_id: u64,
    last_update_time: Option<Instant>,

    // For storing the last non-idle presence
    pre_idle_data: Option<(u64, PresenceData)>,

    // Cache for Discord application details (client_id -> (name, icon_hash))
    client_cache: HashMap<u64, (String, String)>,

    app_registry: AppRegistry,

    // Session tracking for IDEs
    current_ide_workspace: Option<String>,
    ide_workspace_start_time: Option<i64>,

    // Live Claude Code session tracking & precedence
    claude_tracker: ClaudeSessionTracker,
    claude_override_active: bool,
    last_window_snapshot: Option<WindowSnapshot>,
    pending_presence: Option<(u64, PresenceData)>,
    has_committed_presence: bool,
    settle_generation: u64,
}

impl PresenceEngine {
    pub fn new(app_state: AppState) -> Self {
        Self {
            app_state,
            current_state: PresenceState::Disconnected,
            current_data: PresenceData::default(),
            is_idle: false,
            current_client_id: DEFAULT_CLIENT_ID,
            last_update_time: None,
            pre_idle_data: None,
            client_cache: HashMap::new(),
            app_registry: AppRegistry::new(),
            current_ide_workspace: None,
            ide_workspace_start_time: None,
            claude_tracker: ClaudeSessionTracker::new(),
            claude_override_active: false,
            last_window_snapshot: None,
            pending_presence: None,
            has_committed_presence: false,
            settle_generation: 0,
        }
    }

    pub async fn run(mut self, mut rx: mpsc::Receiver<EngineEvent>) {
        info!("Presence Engine started");

        let mut settle_task: Option<tauri::async_runtime::JoinHandle<()>> = None;
        let (settle_tx, mut settle_rx) = mpsc::channel::<(u64, u64, PresenceData)>(10);
        let mut rate_limit_task: Option<tauri::async_runtime::JoinHandle<()>> = None;
        let (flush_tx, mut flush_rx) = mpsc::channel::<()>(4);
        let mut connection_check_interval = tokio::time::interval(Duration::from_secs(1));

        // Initial sync of state to frontend
        self.sync_state().await;

        loop {
            tokio::select! {
                _ = connection_check_interval.tick() => {
                    let settings = self.app_state.get_settings().await;
                    let waiting_timeout_secs =
                        i64::from(settings.claude_code_timeout_minutes).saturating_mul(60);
                    if self
                        .claude_tracker
                        .prune_expired(chrono::Utc::now().timestamp(), waiting_timeout_secs)
                    {
                        self.sync_claude_status().await;
                        if settings.claude_code_enabled && self.claude_override_active {
                            if let Some(session) = self.claude_tracker.active_session().cloned() {
                                let data = build_claude_code_presence(
                                    &session,
                                    self.claude_tracker.active_count(),
                                    settings.claude_code_show_chat_title,
                                );
                                if !self.is_idle {
                                    self.schedule_or_apply_presence(
                                        DEFAULT_CLIENT_ID,
                                        data,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                } else {
                                    self.pre_idle_data = Some((DEFAULT_CLIENT_ID, data));
                                }
                            } else if !self.is_idle {
                                // While idle the flag stays set so that resuming restores
                                // the window instead of the ended session.
                                self.claude_override_active = false;
                                info!("Claude Code ended → restoring window presence");
                                self.restore_window_presence(
                                    &mut settle_task,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            }
                        }
                    }

                    self.sync_state().await;
                }
                Some(event) = rx.recv() => {
                    match event {
                        EngineEvent::WindowChanged { process_name, exe_path, aliases, window_title, is_prioritized, foreground_app } => {
                            let snapshot = WindowSnapshot::from_detection(
                                process_name,
                                exe_path,
                                aliases,
                                window_title,
                                is_prioritized,
                                foreground_app,
                            );
                            self.last_window_snapshot = Some(snapshot.clone());

                            let settings = self.app_state.get_settings().await;
                            let rules = self.app_state.get_app_rules().await;
                            let window_label =
                                resolve_window_label(&snapshot, &rules, &self.app_registry);

                            if let Some(session) = self.shown_claude_session(&settings).await {
                                // Claude Code outranks this app in the Apps list.
                                if !self.claude_override_active {
                                    let project_or_session = session
                                        .project_name
                                        .as_deref()
                                        .unwrap_or(session.session_id.as_str());
                                    info!(
                                        "Claude Code took precedence over {} (project: {})",
                                        window_label, project_or_session
                                    );
                                    self.claude_override_active = true;
                                    self.invalidate_settle_task(&mut settle_task);
                                    let claude_data = build_claude_code_presence(
                                        &session,
                                        self.claude_tracker.active_count(),
                                        settings.claude_code_show_chat_title,
                                    );
                                    if !self.is_idle {
                                        self.schedule_or_apply_presence(
                                            DEFAULT_CLIENT_ID,
                                            claude_data,
                                            &mut rate_limit_task,
                                            &flush_tx,
                                        )
                                        .await;
                                    } else {
                                        self.pre_idle_data = Some((DEFAULT_CLIENT_ID, claude_data));
                                    }
                                } else {
                                    debug!(
                                        "Window {} ignored (Claude Code takes precedence)",
                                        window_label
                                    );
                                }
                                continue;
                            }
                            // No session, or this app is shown instead of it. A Claude Code
                            // update still queued would delay this app by another rate-limit window.
                            if self.claude_override_active && !self.is_idle {
                                self.clear_pending(&mut rate_limit_task);
                            }
                            self.claude_override_active = false;

                            match self.resolve_window_presence(&snapshot, &rules).await {
                                None => {
                                    info!("Clearing presence (no active app)");
                                    self.invalidate_settle_task(&mut settle_task);
                                    self.clear_pending(&mut rate_limit_task);
                                    self.app_state.discord_handle.send(EngineCommand::ClearActivity);
                                    self.current_data = PresenceData::default();
                                    self.current_client_id = DEFAULT_CLIENT_ID;
                                    self.sync_state().await;
                                }
                                Some((client_id, new_data)) => {
                                    if !self.is_idle {
                                        self.invalidate_settle_task(&mut settle_task);

                                        let delay = settings.settle_delay_seconds;
                                        if delay > 0 {
                                            debug!(
                                                "Settling {} ({}s)",
                                                presence_app_label(&new_data),
                                                delay
                                            );
                                        }
                                        let tx = settle_tx.clone();
                                        let data_clone = new_data.clone();
                                        let generation = self.settle_generation;

                                        settle_task = Some(tauri::async_runtime::spawn(async move {
                                            sleep(Duration::from_secs(delay)).await;
                                            let _ = tx.send((generation, client_id, data_clone)).await;
                                        }));
                                    } else {
                                        self.pre_idle_data = Some((client_id, new_data));
                                    }
                                }
                            }
                        }
                        EngineEvent::ClaudeCodeEvent(payload) => {
                            let settings = self.app_state.get_settings().await;
                            if !settings.claude_code_enabled {
                                continue;
                            }

                            let now = chrono::Utc::now().timestamp();
                            if !self.claude_tracker.apply_event(&payload, now) {
                                continue;
                            }

                            let sid_key = if payload.session_id.trim().is_empty() {
                                "default".to_string()
                            } else {
                                payload.session_id.trim().to_string()
                            };
                            if let Some(session_meta_target) = self.claude_tracker.get_session(&sid_key) {
                                let transcript_path = session_meta_target.transcript_path.clone();
                                let cwd = session_meta_target.cwd.clone();
                                if transcript_path.is_some() || cwd.is_some() {
                                    if let Ok(meta) = tokio::task::spawn_blocking(move || {
                                        crate::services::claude_code_metadata::read_session_metadata(
                                            transcript_path.as_deref(),
                                            cwd.as_deref(),
                                        )
                                    })
                                    .await
                                    {
                                        self.claude_tracker.apply_metadata(&sid_key, &meta);
                                    }
                                }
                            }

                            self.sync_claude_status().await;

                            if let Some(session) = self.shown_claude_session(&settings).await {
                                self.invalidate_settle_task(&mut settle_task);
                                let _ = self
                                    .app_state
                                    .app_handle
                                    .emit("priority-info", &PriorityInfo::default());
                                if !self.claude_override_active {
                                    info!("Claude Code took precedence ({})", session.details_text());
                                }
                                self.claude_override_active = true;
                                let claude_data = build_claude_code_presence(
                                    &session,
                                    self.claude_tracker.active_count(),
                                    settings.claude_code_show_chat_title,
                                );
                                if !self.is_idle {
                                    self.schedule_or_apply_presence(
                                        DEFAULT_CLIENT_ID,
                                        claude_data,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                } else {
                                    self.pre_idle_data = Some((DEFAULT_CLIENT_ID, claude_data));
                                }
                            } else if self.claude_override_active && !self.is_idle {
                                self.claude_override_active = false;
                                info!("Claude Code ended → restoring window presence");
                                self.restore_window_presence(
                                    &mut settle_task,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            }
                        }
                        EngineEvent::SelectClaudeCodeSession(session_id) => {
                            debug!(
                                "Claude Code session pin updated: {}",
                                session_id.as_deref().unwrap_or("auto")
                            );
                            if !self.claude_tracker.select_session(session_id) {
                                continue;
                            }
                            self.sync_claude_status().await;

                            let settings = self.app_state.get_settings().await;
                            if settings.claude_code_enabled {
                                if let Some(session) = self.shown_claude_session(&settings).await {
                                    self.invalidate_settle_task(&mut settle_task);
                                    let _ = self
                                        .app_state
                                        .app_handle
                                        .emit("priority-info", &PriorityInfo::default());
                                    if !self.claude_override_active {
                                        info!(
                                            "Claude Code took precedence ({})",
                                            session.details_text()
                                        );
                                    }
                                    self.claude_override_active = true;
                                    let claude_data = build_claude_code_presence(
                                        &session,
                                        self.claude_tracker.active_count(),
                                        settings.claude_code_show_chat_title,
                                    );
                                    if !self.is_idle {
                                        self.schedule_or_apply_presence(
                                            DEFAULT_CLIENT_ID,
                                            claude_data,
                                            &mut rate_limit_task,
                                            &flush_tx,
                                        )
                                        .await;
                                    } else {
                                        self.pre_idle_data = Some((DEFAULT_CLIENT_ID, claude_data));
                                    }
                                }
                            }
                        }
                        EngineEvent::ClaudeCodeDisconnected => {
                            self.claude_tracker.clear();
                            self.sync_claude_status().await;
                            if self.claude_override_active && !self.is_idle {
                                self.claude_override_active = false;
                                info!("Claude Code hidden → restoring window presence");
                                self.restore_window_presence(
                                    &mut settle_task,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            }
                        }
                        EngineEvent::SharedApplicationIdChanged => {
                            self.invalidate_settle_task(&mut settle_task);
                            self.clear_pending(&mut rate_limit_task);
                            // A different Application ID uses a different RPC client; do not
                            // let a stale rate-limit timer or reconnect resend the old client.
                            self.last_update_time = None;

                            let settings = self.app_state.get_settings().await;
                            if self.is_idle {
                                let restored = if settings.claude_code_enabled {
                                    if let Some(session) =
                                        self.shown_claude_session(&settings).await
                                    {
                                        self.claude_override_active = true;
                                        Some((
                                            DEFAULT_CLIENT_ID,
                                            build_claude_code_presence(
                                                &session,
                                                self.claude_tracker.active_count(),
                                                settings.claude_code_show_chat_title,
                                            ),
                                        ))
                                    } else {
                                        self.claude_override_active = false;
                                        self.resolve_last_window_presence().await
                                    }
                                } else {
                                    self.claude_override_active = false;
                                    self.resolve_last_window_presence().await
                                };
                                self.pre_idle_data = restored;

                                let idle_data = idle_presence(&settings.idle_message);
                                self.schedule_or_apply_presence(
                                    DEFAULT_CLIENT_ID,
                                    idle_data,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            } else if settings.claude_code_enabled {
                                if let Some(session) =
                                    self.shown_claude_session(&settings).await
                                {
                                    self.claude_override_active = true;
                                    let claude_data = build_claude_code_presence(
                                        &session,
                                        self.claude_tracker.active_count(),
                                        settings.claude_code_show_chat_title,
                                    );
                                    self.schedule_or_apply_presence(
                                        DEFAULT_CLIENT_ID,
                                        claude_data,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                } else {
                                    self.claude_override_active = false;
                                    self.restore_window_presence(
                                        &mut settle_task,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                }
                            } else {
                                self.claude_override_active = false;
                                self.restore_window_presence(
                                    &mut settle_task,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            }
                        }
                        EngineEvent::ClaudeCodeConfigChanged => {
                            let settings = self.app_state.get_settings().await;
                            if !settings.claude_code_enabled && self.claude_tracker.clear() {
                                self.sync_claude_status().await;
                            }
                            if settings.claude_code_enabled {
                                if let Some(session) = self.shown_claude_session(&settings).await {
                                    self.invalidate_settle_task(&mut settle_task);
                                    let _ = self
                                        .app_state
                                        .app_handle
                                        .emit("priority-info", &PriorityInfo::default());
                                    if !self.claude_override_active {
                                        info!(
                                            "Claude Code took precedence ({})",
                                            session.details_text()
                                        );
                                    }
                                    self.claude_override_active = true;
                                    let claude_data = build_claude_code_presence(
                                        &session,
                                        self.claude_tracker.active_count(),
                                        settings.claude_code_show_chat_title,
                                    );
                                    if !self.is_idle {
                                        self.schedule_or_apply_presence(
                                            DEFAULT_CLIENT_ID,
                                            claude_data,
                                            &mut rate_limit_task,
                                            &flush_tx,
                                        )
                                        .await;
                                    } else {
                                        self.pre_idle_data = Some((DEFAULT_CLIENT_ID, claude_data));
                                    }
                                    continue;
                                }
                            }
                            if !self.is_idle {
                                if self.claude_override_active {
                                    info!("Claude Code hidden → restoring window presence");
                                }
                                self.claude_override_active = false;
                                self.restore_window_presence(
                                    &mut settle_task,
                                    &mut rate_limit_task,
                                    &flush_tx,
                                )
                                .await;
                            }
                        }
                        EngineEvent::ClearPresence => {
                            self.invalidate_settle_task(&mut settle_task);
                            self.clear_pending(&mut rate_limit_task);
                            self.app_state.discord_handle.send(EngineCommand::ClearActivity);
                        }
                        EngineEvent::IdleChanged { idle, idle_minutes } => {
                            let settings = self.app_state.get_settings().await;
                            if !settings.idle_enabled {
                                continue;
                            }

                            if idle && idle_minutes >= settings.idle_threshold_minutes {
                                if !self.is_idle {
                                    info!(
                                        "Idle after {}m → \"{}\"",
                                        idle_minutes, settings.idle_message
                                    );
                                    self.invalidate_settle_task(&mut settle_task);
                                    self.pre_idle_data = Some((self.current_client_id, self.current_data.clone()));
                                    self.is_idle = true;

                                    let idle_data = idle_presence(&settings.idle_message);
                                    self.schedule_or_apply_presence(
                                        DEFAULT_CLIENT_ID,
                                        idle_data,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                }
                            } else if !idle && self.is_idle {
                                info!("Activity resumed → restoring presence");
                                self.is_idle = false;
                                if settings.claude_code_enabled {
                                    if let Some(session) = self.shown_claude_session(&settings).await {
                                        self.pre_idle_data = None;
                                        self.claude_override_active = true;
                                        let claude_data = build_claude_code_presence(
                                            &session,
                                            self.claude_tracker.active_count(),
                                            settings.claude_code_show_chat_title,
                                        );
                                        self.schedule_or_apply_presence(
                                            DEFAULT_CLIENT_ID,
                                            claude_data,
                                            &mut rate_limit_task,
                                            &flush_tx,
                                        )
                                        .await;
                                        continue;
                                    }
                                }

                                if should_restore_window_on_idle_exit(
                                    self.claude_override_active,
                                    self.pre_idle_data.is_some(),
                                ) {
                                    self.claude_override_active = false;
                                    self.pre_idle_data = None;
                                    self.restore_window_presence(
                                        &mut settle_task,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                } else if let Some((client_id, pre_idle)) = self.pre_idle_data.take() {
                                    // Update timestamp to now to reset timer
                                    let mut restored = pre_idle;
                                    restored.timestamp = chrono::Utc::now().timestamp();
                                    self.schedule_or_apply_presence(
                                        client_id,
                                        restored,
                                        &mut rate_limit_task,
                                        &flush_tx,
                                    )
                                    .await;
                                }
                            }
                        }
                        EngineEvent::Shutdown => {
                            info!("Engine received shutdown signal");
                            self.clear_pending(&mut rate_limit_task);
                            self.app_state.discord_handle.send(EngineCommand::Disconnect);
                            break;
                        }
                    }
                }

                Some((generation, client_id, settled_data)) = settle_rx.recv() => {
                    // Aborting a task cannot remove a message it has already queued.
                    // Ignore work from any selection that has since been invalidated.
                    if !is_current_settle_generation(generation, self.settle_generation) {
                        continue;
                    }
                    // This data has survived the anti-flicker delay. Ignore if idle or
                    // if Claude Code took precedence while the settle timer ran.
                    if self.is_idle {
                        continue;
                    }
                    let settings = self.app_state.get_settings().await;
                    if self.shown_claude_session(&settings).await.is_some() {
                        continue;
                    }
                    self.schedule_or_apply_presence(
                        client_id,
                        settled_data,
                        &mut rate_limit_task,
                        &flush_tx,
                    )
                    .await;
                }

                Some(()) = flush_rx.recv() => {
                    rate_limit_task = None;
                    if let Some((client_id, pending_data)) = self.pending_presence.take() {
                        let settings = self.app_state.get_settings().await;
                        self.commit_presence(client_id, pending_data, settings.global_enabled).await;
                    }
                }
            }
        }
    }

    async fn resolve_window_presence(
        &mut self,
        snapshot: &WindowSnapshot,
        rules: &[AppRule],
    ) -> Option<(u64, PresenceData)> {
        // Disambiguate browser forks (e.g. Helium running as `chrome.exe`)
        // before matching rules or the catalog.
        let process_name = resolve_window_effective_name(snapshot, rules, &self.app_registry);

        let priority_info = PriorityInfo {
            active: snapshot.is_prioritized,
            prioritized_app: if snapshot.is_prioritized {
                Some(process_name.clone())
            } else {
                None
            },
            foreground_app: snapshot.foreground_app.clone(),
        };
        let _ = self
            .app_state
            .app_handle
            .emit("priority-info", &priority_info);

        if process_name.is_empty() {
            return None;
        }

        if is_disabled_by_rule(
            &process_name,
            &snapshot.process_name,
            &snapshot.aliases,
            rules,
        ) {
            return None;
        }

        let matched_rule = rules.iter().find(|r| rule_matches(r, &process_name));

        let app_info = self.app_registry.find_app(&process_name).cloned();
        // The app's own choice wins; without one the setting decides.
        let share_window_titles = match matched_rule.and_then(|rule| rule.share_window_title) {
            Some(choice) => choice,
            None => self.app_state.get_settings().await.share_window_titles,
        };
        let titles = title_context(
            &snapshot.process_name,
            &process_name,
            app_info.as_ref(),
            &snapshot.window_title,
            share_window_titles,
        );
        if matched_rule.is_none() && titles.suppresses_presence() {
            return None;
        }

        let client_id = matched_rule
            .and_then(|r| r.client_id.as_deref())
            .and_then(|id| id.trim().parse::<u64>().ok())
            .filter(|&id| id > 0)
            .or_else(|| {
                app_info
                    .as_ref()
                    .and_then(|app| app.client_id.as_deref())
                    .and_then(|id| id.trim().parse::<u64>().ok())
                    .filter(|&id| id > 0)
            })
            .unwrap_or(DEFAULT_CLIENT_ID);
        let client_id = if client_id == DEFAULT_CLIENT_ID {
            let settings = self.app_state.get_settings().await;
            crate::models::types::effective_discord_application_id(
                settings.use_custom_discord_application_id,
                &settings.discord_application_id,
            )
        } else {
            client_id
        };
        let shared_client = BUILT_IN_CLIENT_ID != 0 && client_id == BUILT_IN_CLIENT_ID;
        let default_app_name = app_info.as_ref().map(|app| app.name.clone());

        let (discord_name, discord_icon) = self.resolve_discord_details(client_id).await;
        let discord_name = if shared_client { None } else { discord_name };

        // Editor/IDE windows get rich presence (file, workspace, language icon)
        // unless their Apps rule carries custom text.
        let use_rich_ide = matched_rule.map_or(true, |rule| {
            rule_has_default_text(&rule.display_name, &rule.details, &rule.state)
        });
        let (ide_ctx, editor_ctx) =
            extract_editor_context(app_info.as_ref(), &snapshot.window_title);

        let new_data = if use_rich_ide {
            if let Some(ide_ctx) = ide_ctx {
                let workspace_key = format!(
                    "{:?}:{}",
                    ide_ctx.ide,
                    ide_ctx.workspace_name.as_deref().unwrap_or("")
                );
                let timestamp = self.track_ide_workspace_timestamp(workspace_key);
                crate::services::activity_builder::ActivityBuilder::build(&ide_ctx, timestamp)
            } else if let (Some(app), Some(editor_ctx)) = (app_info.as_ref(), editor_ctx) {
                let workspace_key = format!(
                    "{}:{}",
                    app.id,
                    editor_ctx.workspace_name.as_deref().unwrap_or("")
                );
                let timestamp = self.track_ide_workspace_timestamp(workspace_key);
                let custom_large_image = matched_rule.and_then(|rule| {
                    let image = rule.large_image.trim();
                    (!image.is_empty()
                        && !image.eq_ignore_ascii_case("auto")
                        && !image.eq_ignore_ascii_case("default"))
                    .then_some(image)
                });
                build_editor_presence(
                    app,
                    discord_name,
                    discord_icon,
                    custom_large_image,
                    &editor_ctx,
                    timestamp,
                )
            } else {
                self.current_ide_workspace = None;
                self.ide_workspace_start_time = None;
                match matched_rule {
                    Some(rule) => build_presence_from_rule(
                        &self.app_registry,
                        rule,
                        &process_name,
                        &snapshot.window_title,
                        titles,
                        discord_icon,
                        shared_client,
                    ),
                    None => build_fallback_presence(
                        &self.app_registry,
                        &process_name,
                        &snapshot.window_title,
                        titles,
                        discord_name,
                        discord_icon,
                        default_app_name,
                    ),
                }
            }
        } else {
            self.current_ide_workspace = None;
            self.ide_workspace_start_time = None;
            match matched_rule {
                Some(rule) => build_presence_from_rule(
                    &self.app_registry,
                    rule,
                    &process_name,
                    &snapshot.window_title,
                    titles,
                    discord_icon,
                    shared_client,
                ),
                None => build_fallback_presence(
                    &self.app_registry,
                    &process_name,
                    &snapshot.window_title,
                    titles,
                    discord_name,
                    discord_icon,
                    default_app_name,
                ),
            }
        };

        Some((client_id, new_data))
    }

    fn track_ide_workspace_timestamp(&mut self, workspace_key: String) -> i64 {
        if self.current_ide_workspace.as_ref() != Some(&workspace_key) {
            self.current_ide_workspace = Some(workspace_key);
            self.ide_workspace_start_time = Some(chrono::Utc::now().timestamp());
        }
        self.ide_workspace_start_time
            .unwrap_or_else(|| chrono::Utc::now().timestamp())
    }

    /// The Claude Code session to show instead of the window presence: the active
    /// session, when the integration is on and Claude Code takes precedence over
    /// the app window detection selected (see [`claude_code_takes_precedence`]).
    async fn shown_claude_session(&self, settings: &Settings) -> Option<ClaudeSession> {
        if !settings.claude_code_enabled {
            return None;
        }
        let session = self.claude_tracker.active_session()?;
        let rules = self.app_state.get_app_rules().await;
        let window_app = self
            .last_window_snapshot
            .as_ref()
            .map(|snapshot| resolve_window_effective_name(snapshot, &rules, &self.app_registry));
        let ranked: Vec<(&str, bool)> = rules
            .iter()
            .map(|r| (r.process_name.as_str(), r.enabled))
            .collect();
        claude_code_takes_precedence(
            &ranked,
            window_app.as_deref(),
            settings.priority_mode_enabled,
        )
        .then(|| session.clone())
    }

    async fn resolve_last_window_presence(&mut self) -> Option<(u64, PresenceData)> {
        let snapshot = self.last_window_snapshot.clone()?;
        let rules = self.app_state.get_app_rules().await;
        self.resolve_window_presence(&snapshot, &rules).await
    }

    async fn restore_window_presence(
        &mut self,
        settle_task: &mut Option<tauri::async_runtime::JoinHandle<()>>,
        rate_limit_task: &mut Option<tauri::async_runtime::JoinHandle<()>>,
        flush_tx: &mpsc::Sender<()>,
    ) {
        self.invalidate_settle_task(settle_task);
        let Some(snapshot) = self.last_window_snapshot.clone() else {
            self.schedule_or_apply_presence(
                DEFAULT_CLIENT_ID,
                PresenceData::default(),
                rate_limit_task,
                flush_tx,
            )
            .await;
            return;
        };

        let rules = self.app_state.get_app_rules().await;
        match self.resolve_window_presence(&snapshot, &rules).await {
            Some((client_id, data)) => {
                self.schedule_or_apply_presence(client_id, data, rate_limit_task, flush_tx)
                    .await;
            }
            None => {
                self.clear_pending(rate_limit_task);
                self.app_state
                    .discord_handle
                    .send(EngineCommand::ClearActivity);
                self.current_data = PresenceData::default();
                self.current_client_id = DEFAULT_CLIENT_ID;
                self.sync_state().await;
            }
        }
    }

    async fn sync_claude_status(&self) {
        let show_chat_title = self
            .app_state
            .get_settings()
            .await
            .claude_code_show_chat_title;
        let active_count = self.claude_tracker.active_count();
        let active_session = self.claude_tracker.active_session();
        let active_project = active_session.and_then(|s| s.project_name.clone());
        let active_activity = active_session.map(|s| s.state_text_rich(show_chat_title));
        let selected_session_id = active_session.map(|s| s.session_id.clone());
        let pinned_session_id = self
            .claude_tracker
            .pinned_session_id()
            .map(ToString::to_string);
        let sessions: Vec<ClaudeSessionSummary> = self
            .claude_tracker
            .sessions_ordered()
            .into_iter()
            .map(|s| ClaudeSessionSummary {
                session_id: s.session_id.clone(),
                project_name: s.project_name.clone(),
                chat_title: s.chat_title.clone(),
                activity: s.action_text(),
                is_waiting: s.activity.is_waiting(),
                model: s.model.clone(),
                git_branch: s.git_branch.clone(),
                started_at: s.started_at,
                last_event_at: s.last_event_at,
            })
            .collect();

        if self
            .app_state
            .set_claude_session_snapshot(
                active_count,
                active_project,
                active_activity,
                sessions,
                selected_session_id,
                pinned_session_id,
            )
            .await
        {
            let status = self.app_state.get_claude_code_status().await;
            let _ = self
                .app_state
                .app_handle
                .emit("claude-code-status-changed", &status);
        }
    }

    fn invalidate_settle_task(
        &mut self,
        settle_task: &mut Option<tauri::async_runtime::JoinHandle<()>>,
    ) {
        self.settle_generation = next_settle_generation(self.settle_generation);
        if let Some(task) = settle_task.take() {
            task.abort();
        }
    }

    fn clear_pending(
        &mut self,
        rate_limit_task: &mut Option<tauri::async_runtime::JoinHandle<()>>,
    ) {
        self.pending_presence = None;
        if let Some(task) = rate_limit_task.take() {
            task.abort();
        }
    }

    async fn sync_state(&mut self) {
        let is_connected = self.app_state.discord_handle.is_connected();

        // Use AppState connection status helper
        let (conn_changed, state_changed, new_state) =
            self.app_state.update_connection_status(is_connected).await;

        if conn_changed {
            if is_connected {
                let settings = self.app_state.get_settings().await;
                if should_resend_on_reconnect(settings.global_enabled, self.current_client_id) {
                    info!(
                        "Discord reconnected → resending {}",
                        presence_app_label(&self.current_data)
                    );
                    self.app_state
                        .discord_handle
                        .send(EngineCommand::SetActivity {
                            client_id: self.current_client_id,
                            data: self.current_data.clone(),
                        });
                }
            }
            let conn_payload = self.app_state.get_connection_status().await;
            let _ = self
                .app_state
                .app_handle
                .emit("connection-changed", &conn_payload);
        }

        if state_changed {
            self.current_state = new_state;
            let _ = self.app_state.app_handle.emit("state-changed", &new_state);
        }

        // Sync presence data and source
        let presence_changed = self
            .app_state
            .update_presence_data(self.current_client_id, self.current_data.clone())
            .await;
        if presence_changed {
            let _ = self
                .app_state
                .app_handle
                .emit("presence-updated", &self.current_data);
        }

        crate::interface::tray::refresh_tray_from_state(&self.app_state).await;
    }

    async fn resolve_discord_details(
        &mut self,
        client_id: u64,
    ) -> (Option<String>, Option<String>) {
        if client_id == DEFAULT_CLIENT_ID {
            return (None, None);
        }

        if !self.client_cache.contains_key(&client_id) {
            if self.client_cache.len() >= 64 {
                self.client_cache.clear();
            }
            if let Some((name, icon_hash)) = fetch_discord_app_details(client_id).await {
                self.client_cache.insert(client_id, (name, icon_hash));
            } else {
                self.client_cache
                    .insert(client_id, (String::new(), String::new()));
            }
        }

        let cached_details = self.client_cache.get(&client_id);
        let mut discord_icon = None;
        let mut discord_name = None;

        if let Some((name, icon_hash)) = cached_details {
            if !name.is_empty() {
                discord_name = Some(name.clone());
            }
            if !icon_hash.is_empty() {
                discord_icon = Some(format!(
                    "https://cdn.discordapp.com/app-icons/{}/{}.png?size=128",
                    client_id, icon_hash
                ));
            }
        }

        (discord_name, discord_icon)
    }

    /// Makes a presence match what Discord will show: the large image becomes a
    /// URL Discord can render and `activity_name` the title Discord prints.
    async fn prepare_for_discord(&self, client_id: u64, data: &mut PresenceData) {
        let effective_client_id = if client_id == DEFAULT_CLIENT_ID {
            let settings = self.app_state.get_settings().await;
            crate::models::types::effective_discord_application_id(
                settings.use_custom_discord_application_id,
                &settings.discord_application_id,
            )
        } else {
            client_id
        };
        let discord_name = self
            .client_cache
            .get(&effective_client_id)
            .map(|(name, _)| name.as_str());
        prepare_for_discord(
            &self.app_registry,
            effective_client_id,
            BUILT_IN_CLIENT_ID,
            discord_name,
            data,
        );
    }

    /// Applies `new_data` immediately when outside Discord's 15-second rate-limit
    /// window, or coalesces it into a single pending slot flushed once the window
    /// opens so rapid events never block the engine loop.
    async fn schedule_or_apply_presence(
        &mut self,
        client_id: u64,
        mut new_data: PresenceData,
        rate_limit_task: &mut Option<tauri::async_runtime::JoinHandle<()>>,
        flush_tx: &mpsc::Sender<()>,
    ) {
        self.prepare_for_discord(client_id, &mut new_data).await;

        if self.pending_presence.is_none()
            && client_id == self.current_client_id
            && same_visible_content(&new_data, &self.current_data)
        {
            return;
        }

        let settings = self.app_state.get_settings().await;
        // While sharing is off the presence is still tracked and shown in the
        // preview; `AppState::update_settings` sends it when sharing turns on.
        let sharing = settings.global_enabled;

        if let (true, Some(last_time)) = (sharing, self.last_update_time) {
            let elapsed = last_time.elapsed();
            let debounce = Duration::from_secs(settings.debounce_seconds.max(15)); // Discord requires ~15s
            if elapsed < debounce {
                let wait_time = debounce - elapsed;
                debug!(
                    "Rate-limited: queuing {} in {:.1}s ({})",
                    presence_app_label(&new_data),
                    wait_time.as_secs_f64(),
                    format_presence_summary(&new_data)
                );
                self.pending_presence = Some((client_id, new_data));
                if rate_limit_task.is_none() {
                    let tx = flush_tx.clone();
                    *rate_limit_task = Some(tauri::async_runtime::spawn(async move {
                        sleep(wait_time).await;
                        let _ = tx.send(()).await;
                    }));
                }
                return;
            }
        }

        self.clear_pending(rate_limit_task);
        self.commit_presence(client_id, new_data, sharing).await;
    }

    async fn commit_presence(&mut self, client_id: u64, mut new_data: PresenceData, sharing: bool) {
        let client_id = if client_id == DEFAULT_CLIENT_ID {
            let settings = self.app_state.get_settings().await;
            crate::models::types::effective_discord_application_id(
                settings.use_custom_discord_application_id,
                &settings.discord_application_id,
            )
        } else {
            client_id
        };
        if client_id == self.current_client_id
            && same_visible_content(&new_data, &self.current_data)
        {
            return;
        }

        new_data.timestamp = resolve_timestamp(
            self.current_client_id,
            self.current_data.timestamp,
            client_id,
            new_data.timestamp,
            chrono::Utc::now().timestamp(),
        );

        let prev_label = presence_app_label(&self.current_data).to_string();
        let next_label = presence_app_label(&new_data).to_string();
        let summary = format_presence_summary(&new_data);
        let suffix = if sharing { "" } else { " (sharing paused)" };

        if !self.has_committed_presence {
            info!("Active: {} | {}{}", next_label, summary, suffix);
        } else if prev_label != next_label {
            info!(
                "Switch: {} → {} | {}{}",
                prev_label, next_label, summary, suffix
            );
        } else {
            info!("Update: {} | {}{}", next_label, summary, suffix);
        }
        self.has_committed_presence = true;

        self.current_data = new_data;
        self.current_client_id = client_id;

        if sharing {
            self.last_update_time = Some(Instant::now());
            self.app_state
                .discord_handle
                .send(EngineCommand::SetActivity {
                    client_id: self.current_client_id,
                    data: self.current_data.clone(),
                });
        }

        // Sync to shared state and emit events
        self.sync_state().await;
    }
}

/// Chooses the timestamp for an outgoing presence: honors explicit non-zero
/// session/workspace timestamps (e.g. Claude Code sessions, IDEs, idle),
/// otherwise preserves the current timer on the same client ID.
fn resolve_timestamp(
    current_client_id: u64,
    current_timestamp: i64,
    next_client_id: u64,
    requested_timestamp: i64,
    now: i64,
) -> i64 {
    if requested_timestamp > 0 {
        requested_timestamp
    } else if next_client_id == current_client_id && current_timestamp > 0 {
        current_timestamp
    } else {
        now
    }
}

/// Builds the presence payload for an active Claude Code session.
pub fn build_claude_code_presence(
    session: &ClaudeSession,
    active_count: usize,
    show_chat_title: bool,
) -> PresenceData {
    PresenceData {
        activity_name: String::new(),
        details: session.details_text(),
        state: session.state_text_rich(show_chat_title),
        large_image: CLAUDE_CODE_CATALOG_ID.to_string(),
        large_text: session.large_text(active_count),
        small_image: String::new(),
        small_text: String::new(),
        timestamp: session.started_at,
    }
}

/// Normalizes a process or rule name for matching: trimmed, lowercase, without `.exe`.
pub fn normalize_process_name(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    match lower.strip_suffix(".exe") {
        Some(stripped) => stripped.to_string(),
        None => lower,
    }
}

/// Whether an enabled rule targets the given process name.
pub fn rule_matches(rule: &AppRule, process_name: &str) -> bool {
    rule.enabled
        && normalize_process_name(&rule.process_name) == normalize_process_name(process_name)
}

/// Returns `true` when the detected process (or one of its aliases) matches a
/// user rule that has been explicitly disabled (`enabled: false`), and no
/// enabled rule matches it.
pub fn is_disabled_by_rule(
    effective_name: &str,
    raw_process: &str,
    aliases: &[String],
    rules: &[AppRule],
) -> bool {
    let candidates: Vec<&str> = [effective_name, raw_process]
        .into_iter()
        .chain(aliases.iter().map(String::as_str))
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .collect();

    if candidates
        .iter()
        .any(|c| rules.iter().any(|r| rule_matches(r, c)))
    {
        return false;
    }

    candidates.iter().any(|c| {
        let target = normalize_process_name(c);
        rules.iter().any(|r| {
            !r.enabled
                && !r.process_name.eq_ignore_ascii_case(CLAUDE_CODE_RULE_ID)
                && normalize_process_name(&r.process_name) == target
        })
    })
}

/// Resolves a window snapshot to its effective app name, applying browser
/// fork disambiguation (e.g. Helium running as `chrome.exe`) before rule and
/// catalog alias lookup.
fn resolve_window_effective_name(
    snapshot: &WindowSnapshot,
    rules: &[AppRule],
    registry: &AppRegistry,
) -> String {
    if let Some(browser_id) = crate::domain::browser::disambiguate_browser(
        &snapshot.process_name,
        snapshot.exe_path.as_deref(),
        &snapshot.window_title,
    ) {
        return browser_id.to_string();
    }
    resolve_effective_name(&snapshot.process_name, &snapshot.aliases, rules, registry)
}

/// Picks the name the engine uses for a window: the first candidate
/// (`process_name`, then `aliases`) that matches an enabled rule, else the
/// first that matches the app catalog, else `process_name` unchanged.
pub fn resolve_effective_name(
    process_name: &str,
    aliases: &[String],
    rules: &[AppRule],
    registry: &AppRegistry,
) -> String {
    if aliases.is_empty() {
        return process_name.to_string();
    }

    let candidates: Vec<&str> = std::iter::once(process_name)
        .chain(aliases.iter().map(String::as_str))
        .filter(|c| !c.trim().is_empty())
        .collect();

    if let Some(c) = candidates
        .iter()
        .find(|c| rules.iter().any(|r| rule_matches(r, c)))
    {
        return c.to_string();
    }

    if let Some(c) = candidates.iter().find(|c| registry.find_app(c).is_some()) {
        return c.to_string();
    }

    process_name.to_string()
}

/// Extracts IDE/editor context from a window title, gated so non-editor
/// processes (such as browsers) are never misclassified as IDEs.
fn extract_editor_context(
    app: Option<&AppEntry>,
    window_title: &str,
) -> (Option<IdeContext>, Option<EditorTitleContext>) {
    if app.is_none_or(|a| a.category == "editor") {
        if let Some(ide_ctx) = crate::services::title_parser::TitleParser::parse(window_title) {
            return (Some(ide_ctx), None);
        }
    }
    if let Some(editor_app) = app.filter(|a| a.category == "editor") {
        return (
            None,
            Some(parse_editor_title(
                &editor_app.id,
                &editor_app.name,
                window_title,
            )),
        );
    }
    (None, None)
}

fn build_editor_presence(
    app: &AppEntry,
    discord_name: Option<String>,
    discord_icon: Option<String>,
    custom_large_image: Option<&str>,
    editor_ctx: &EditorTitleContext,
    timestamp: i64,
) -> PresenceData {
    let editor_name = discord_name.unwrap_or_else(|| app.name.clone());
    let large_image = custom_large_image
        .map(str::to_string)
        .or_else(|| app.icon_url.clone())
        .or(discord_icon)
        .unwrap_or_default();
    let (small_image, small_text) = editor_ctx.language_badge();

    PresenceData {
        activity_name: String::new(),
        details: ide_details(&editor_name, editor_ctx.workspace_name.as_deref()),
        state: ide_state(
            editor_ctx.file_name.as_deref(),
            editor_ctx.workspace_name.as_deref(),
            editor_ctx.language.map(|lang| lang.name),
        ),
        large_image,
        large_text: editor_name,
        small_image,
        small_text,
        timestamp,
    }
}

/// What the title rules need to know about the window being shown. Built once
/// per window by [`title_context`] and used for every piece of title text.
#[derive(Debug, Clone, Copy)]
struct TitleContext<'a> {
    /// Catalog category the title rules apply: the app's own, `security` for
    /// any privacy-sensitive app, `generic` for an app outside the catalog.
    category: &'a str,
    /// Whether the app is privacy-sensitive (password managers, Tor Browser).
    sensitive_app: bool,
    /// Classification of the window when it belongs to a browser.
    browser_privacy: Option<WindowPrivacy>,
    /// The user's `share_window_titles` setting.
    share_window_titles: bool,
}

impl TitleContext<'_> {
    /// The title text a generated activity line may use.
    fn generated<'t>(&self, window_title: &'t str) -> &'t str {
        publishable_title(
            window_title,
            self.category,
            self.browser_privacy,
            TitleSource::Generated {
                share_window_titles: self.share_window_titles,
            },
        )
    }

    /// Whether the window shows no presence at all when no rule matches it: a
    /// privacy-sensitive app or a private browser window. A browser that cannot
    /// signal a private window is not suppressed; it is shown without its
    /// page title.
    fn suppresses_presence(&self) -> bool {
        self.sensitive_app || self.browser_privacy == Some(WindowPrivacy::Private)
    }

    /// The title text a rule's `{title}` placeholder may render.
    fn placeholder<'t>(&self, window_title: &'t str) -> &'t str {
        publishable_title(
            window_title,
            self.category,
            self.browser_privacy,
            TitleSource::RulePlaceholder,
        )
    }
}

/// Builds the [`TitleContext`] for a window. `detected_process` is the name
/// detection reported and `process_name` the effective name after browser
/// disambiguation and alias lookup; a window counts as a browser window when
/// either one is a browser.
fn title_context<'a>(
    detected_process: &str,
    process_name: &str,
    app: Option<&'a AppEntry>,
    window_title: &str,
    share_window_titles: bool,
) -> TitleContext<'a> {
    let sensitive_app = is_privacy_sensitive_app(
        process_name,
        app.map(|a| a.id.as_str()),
        app.map(|a| a.category.as_str()),
    );
    let browser_id = match app {
        Some(app) if app.category == "browser" => Some(app.id.as_str()),
        _ if is_browser_process(process_name) => Some(process_name),
        _ if is_browser_process(detected_process) => Some(detected_process),
        _ => None,
    };
    TitleContext {
        category: if sensitive_app {
            "security"
        } else {
            app.map_or("generic", |a| a.category.as_str())
        },
        sensitive_app,
        browser_privacy: browser_id.map(|id| classify_browser_window(id, window_title)),
        share_window_titles,
    }
}

fn build_presence_from_rule(
    registry: &AppRegistry,
    rule: &crate::models::types::AppRule,
    process_name: &str,
    window_title: &str,
    titles: TitleContext,
    discord_icon: Option<String>,
    shared_client: bool,
) -> PresenceData {
    let app = registry.find_app(process_name);
    // `{file}` falls back to this line, so it follows the same title rules as
    // a generated presence.
    let activity_title = titles.generated(window_title);
    let activity = match app {
        Some(app) => format_app_presence(&app.category, &app.id, &app.name, activity_title),
        None => format_app_presence("generic", "", &rule.display_name, activity_title),
    };
    let (ide_ctx, editor_ctx) = extract_editor_context(app, window_title);
    let (editor_file, editor_lang) = if let Some(ctx) = ide_ctx {
        let lang = ctx.file_name.as_deref().and_then(detect_language);
        (ctx.file_name, lang)
    } else if let Some(ctx) = editor_ctx {
        (ctx.file_name, ctx.language)
    } else {
        (None, None)
    };
    let fallback_file = activity.strip_prefix("Editing ").unwrap_or(&activity);
    let file_name = editor_file.as_deref().unwrap_or(fallback_file);

    // The placeholder is the user's opt-in for this app, but a private window,
    // a title-free app or sensitive text still renders as nothing.
    let title_text = titles.placeholder(window_title);
    let rendered_details = rule
        .details
        .replace("{file}", file_name)
        .replace("{title}", title_text);
    let state = rule
        .state
        .replace("{file}", file_name)
        .replace("{title}", title_text)
        .trim()
        .to_string();
    // A rule that still has the picker's default text shows the generated
    // activity (`Browsing GitHub`) once title sharing is on for the app and
    // there is title text to show. Custom text always stays.
    let is_editor = app.is_some_and(|app| app.category == "editor");
    let state = if !is_editor
        && !activity_title.is_empty()
        && rule_has_default_text(&rule.display_name, &rule.details, &rule.state)
    {
        activity.clone()
    } else {
        state
    };

    let image = rule.large_image.trim();
    let large_image = if image.is_empty() || image == "auto" || image == "default" {
        app.and_then(|app| app.icon_url.clone())
            .or(discord_icon)
            .unwrap_or_default()
    } else {
        // Resolved to a URL by `prepare_for_discord`.
        image.to_string()
    };

    let (small_image, small_text) = match editor_lang {
        Some(lang) => (language_icon_url(lang.icon), lang.name.to_string()),
        None => (String::new(), String::new()),
    };

    PresenceData {
        activity_name: String::new(),
        details: rule_details(&rule.display_name, &rendered_details, shared_client),
        state,
        large_image,
        large_text: rule.display_name.clone(),
        small_image,
        small_text,
        timestamp: 0,
    }
}

/// Presence for an app no rule matches: the catalog (or Discord) name as
/// `details`, the category's activity line as `state`.
fn build_fallback_presence(
    registry: &AppRegistry,
    process_name: &str,
    window_title: &str,
    titles: TitleContext,
    discord_name: Option<String>,
    discord_icon: Option<String>,
    default_app_name: Option<String>,
) -> PresenceData {
    let app = registry.find_app(process_name);
    let app_name = discord_name
        .or(default_app_name)
        .unwrap_or_else(|| display_process_name(process_name));
    let category = app.map_or("generic", |app| app.category.as_str());
    let app_id = app.map_or("", |app| app.id.as_str());

    PresenceData {
        activity_name: String::new(),
        details: app_name.clone(),
        state: format_app_presence(category, app_id, &app_name, titles.generated(window_title)),
        large_image: app
            .and_then(|app| app.icon_url.clone())
            .or(discord_icon)
            .unwrap_or_default(),
        large_text: app_name,
        small_image: String::new(),
        small_text: String::new(),
        timestamp: 0,
    }
}

/// See [`PresenceEngine::prepare_for_discord`]. `discord_name` is the name Discord
/// reported for `client_id`'s application, if it was looked up.
fn prepare_for_discord(
    registry: &AppRegistry,
    client_id: u64,
    shared_client_id: u64,
    discord_name: Option<&str>,
    data: &mut PresenceData,
) {
    let shared_client = shared_client_id != 0 && client_id == shared_client_id;
    let lookup = |key: &str| {
        registry
            .find_by_id_or_executable(key)
            .and_then(|app| app.icon_url.clone())
    };
    data.large_image = resolve_large_image(&data.large_image, shared_client, &lookup);
    data.small_image = resolve_small_image(&data.small_image, shared_client, &lookup);
    data.activity_name = activity_name(shared_client, discord_name, &data.large_text);
}

/// Whether two presences show the same thing (everything but the timer start).
fn same_visible_content(a: &PresenceData, b: &PresenceData) -> bool {
    PresenceData {
        timestamp: 0,
        ..a.clone()
    } == PresenceData {
        timestamp: 0,
        ..b.clone()
    }
}

/// A process name as shown to people: trimmed, without a `.exe` suffix.
fn display_process_name(process_name: &str) -> String {
    let name = process_name.trim();
    let name = if name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(".exe") {
        &name[..name.len() - 4]
    } else {
        name
    };
    if name.is_empty() {
        "Unknown app".to_string()
    } else {
        name.to_string()
    }
}

/// Presence shown while the user is idle; `message` is the user's idle message.
fn idle_presence(message: &str) -> PresenceData {
    PresenceData {
        activity_name: String::new(),
        details: message.to_string(),
        state: "Idle".to_string(),
        large_image: String::new(),
        large_text: "Idle".to_string(),
        small_image: String::new(),
        small_text: String::new(),
        timestamp: chrono::Utc::now().timestamp(),
    }
}

fn presence_app_label(data: &PresenceData) -> &str {
    let details = data.details.trim();
    if details.starts_with("Claude Code") {
        return "Claude Code";
    }
    let large_text = data.large_text.trim();
    if !large_text.is_empty() {
        return large_text;
    }
    if !details.is_empty() {
        return details;
    }
    "Unknown"
}

fn format_presence_summary(data: &PresenceData) -> String {
    let details = data.details.trim();
    let state = data.state.trim();
    match (details.is_empty(), state.is_empty()) {
        (false, false) => format!("\"{details}\" · \"{state}\""),
        (false, true) => format!("\"{details}\""),
        (true, false) => format!("\"{state}\""),
        (true, true) => "No details".to_string(),
    }
}

fn resolve_window_label(
    snapshot: &WindowSnapshot,
    rules: &[AppRule],
    registry: &AppRegistry,
) -> String {
    let effective = resolve_window_effective_name(snapshot, rules, registry);
    if effective.is_empty() {
        return "Unknown".to_string();
    }
    if let Some(rule) = rules.iter().find(|r| rule_matches(r, &effective)) {
        if !rule.display_name.trim().is_empty() {
            return rule.display_name.trim().to_string();
        }
    }
    if let Some(app) = registry.find_app(&effective) {
        return app.name.clone();
    }
    display_process_name(&effective)
}

/// Helper function to spawn the engine task
pub fn start_engine(rx: mpsc::Receiver<EngineEvent>, app_state: AppState) {
    let engine = PresenceEngine::new(app_state);
    tauri::async_runtime::spawn(async move {
        engine.run(rx).await;
    });
}

fn next_settle_generation(current: u64) -> u64 {
    current.wrapping_add(1)
}

fn is_current_settle_generation(message_generation: u64, current_generation: u64) -> bool {
    message_generation == current_generation
}

/// Whether the current presence is sent again when Discord comes back. A cleared
/// presence has no Application ID, and the Discord thread stops its client when it
/// receives that sentinel, so there is nothing to resend.
fn should_resend_on_reconnect(sharing: bool, client_id: u64) -> bool {
    sharing && client_id != DEFAULT_CLIENT_ID
}

fn should_restore_window_on_idle_exit(
    claude_override_active: bool,
    has_saved_presence: bool,
) -> bool {
    claude_override_active || !has_saved_presence
}

#[cfg(test)]
#[path = "../../tests/unit/engine/mod.rs"]
mod tests;
