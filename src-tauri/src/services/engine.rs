//! # Presence Engine Module
//!
//! The core brain of the application. Processes incoming events, applies priority rules,
//! handles debounce and anti-flicker, and sends updates to the Discord RPC thread.

use crate::domain::application_id::{
    effective_discord_application_id, BUILT_IN_CLIENT_ID, DEFAULT_CLIENT_ID,
};
use crate::domain::catalog::AppCatalog;
use crate::domain::claude_code::{
    claude_code_takes_precedence, ClaudeSession, ClaudeSessionSummary, ClaudeSessionTracker,
};
use crate::domain::ide::activity_builder::ActivityBuilder;
use crate::domain::presence::{rule_has_default_text, PresenceData, PriorityInfo};
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::window_presence::*;
use crate::models::types::{AppState, EngineCommand, EngineEvent};
use log::{debug, info};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration, Instant};

/// The wall clock, in seconds since the Unix epoch.
fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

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

pub struct PresenceEngine {
    app_state: AppState,

    current_data: PresenceData,
    is_idle: bool,
    current_client_id: u64,
    last_update_time: Option<Instant>,

    // For storing the last non-idle presence
    pre_idle_data: Option<(u64, PresenceData)>,

    // Cache for Discord application details (client_id -> (name, icon_hash))
    client_cache: HashMap<u64, (String, String)>,

    catalog: Arc<AppCatalog>,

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
    pub fn new(app_state: AppState, catalog: Arc<AppCatalog>) -> Self {
        Self {
            app_state,
            current_data: PresenceData::default_at(now()),
            is_idle: false,
            current_client_id: DEFAULT_CLIENT_ID,
            last_update_time: None,
            pre_idle_data: None,
            client_cache: HashMap::new(),
            catalog,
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
                        .prune_expired(now(), waiting_timeout_secs)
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
                                resolve_window_label(&snapshot, &rules, &self.catalog);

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
                                    self.current_data = PresenceData::default_at(now());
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

                            let now = now();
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

                                let idle_data = idle_presence(&settings.idle_message, now());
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

                                    let idle_data = idle_presence(&settings.idle_message, now());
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
                                    restored.timestamp = now();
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
        let process_name = resolve_window_effective_name(snapshot, rules, &self.catalog);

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

        let matched_rule = match window_rule(snapshot, rules, &self.catalog) {
            Some(rule) if !rule.enabled => return None,
            Some(rule) => Some(&rules[rule.index]),
            None => None,
        };

        let app_info = self.catalog.find_app(&process_name).cloned();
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
            effective_discord_application_id(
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
                ActivityBuilder::build(&ide_ctx, timestamp)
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
                        &self.catalog,
                        rule,
                        &process_name,
                        &snapshot.window_title,
                        titles,
                        discord_icon,
                        shared_client,
                    ),
                    None => build_fallback_presence(
                        &self.catalog,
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
                    &self.catalog,
                    rule,
                    &process_name,
                    &snapshot.window_title,
                    titles,
                    discord_icon,
                    shared_client,
                ),
                None => build_fallback_presence(
                    &self.catalog,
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
            self.ide_workspace_start_time = Some(now());
        }
        self.ide_workspace_start_time.unwrap_or_else(|| now())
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
        let snapshot = self.last_window_snapshot.as_ref();
        let window_app =
            snapshot.map(|snapshot| resolve_window_effective_name(snapshot, &rules, &self.catalog));
        let window_rule = snapshot
            .and_then(|snapshot| window_rule(snapshot, &rules, &self.catalog))
            .filter(|rule| rule.enabled);
        claude_code_takes_precedence(
            &rules,
            window_app.as_deref(),
            window_rule.map(|rule| rule.index),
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
                PresenceData::default_at(now()),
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
                self.current_data = PresenceData::default_at(now());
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
            effective_discord_application_id(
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
            &self.catalog,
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
            effective_discord_application_id(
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
            now(),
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

/// Helper function to spawn the engine task
pub fn start_engine(
    rx: mpsc::Receiver<EngineEvent>,
    app_state: AppState,
    catalog: Arc<AppCatalog>,
) {
    let engine = PresenceEngine::new(app_state, catalog);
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
