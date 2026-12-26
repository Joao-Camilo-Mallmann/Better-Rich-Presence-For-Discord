//! Shared state and messages. The plain data types live in `domain/`; the
//! re-exports below go away when the last caller has moved.

pub use crate::domain::application_id::*;
pub use crate::domain::claude_code::{ClaudeCodeStatus, ClaudeSessionSummary};
pub use crate::domain::connection::*;
pub use crate::domain::presence::{PresenceData, PriorityInfo};
pub use crate::domain::rule::AppRule;
pub use crate::domain::settings::Settings;

/// Events produced by watchers and consumed by the presence engine.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// The foreground window changed to a new process.
    WindowChanged {
        process_name: String,
        /// Full executable path when available (used to disambiguate browser
        /// forks that share an upstream binary name such as `chrome.exe`).
        exe_path: Option<String>,
        /// Alternative lowercase names for the same app (e.g. the Linux window
        /// class or kernel process name). The engine tries them, in order, when
        /// `process_name` matches no rule or catalog entry. Empty on Windows.
        aliases: Vec<String>,
        window_title: String,
        is_prioritized: bool,
        foreground_app: Option<String>,
    },
    /// Idle status. Sent on every change of the idle-minute count while idle,
    /// and once with `idle: false` when the user becomes active again.
    IdleChanged { idle: bool, idle_minutes: u32 },
    /// A Claude Code HTTP hook event arrived on the localhost receiver.
    ClaudeCodeEvent(crate::domain::claude_code::ClaudeHookPayload),
    /// The user pinned or unpinned a specific Claude Code chat session.
    SelectClaudeCodeSession(Option<String>),
    /// The user disconnected Claude Code hooks from Settings.
    ClaudeCodeDisconnected,
    /// The shared Discord Application ID selection changed; rebuild the active presence.
    SharedApplicationIdChanged,
    /// Settings affecting Claude Code integration changed.
    ClaudeCodeConfigChanged,
}

/// Commands sent from the engine to the dedicated Discord RPC thread.
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Set/update the current activity on Discord.
    SetActivity { client_id: u64, data: PresenceData },
    /// Clear the current activity.
    ClearActivity,
    /// Gracefully disconnect from Discord IPC.
    Disconnect,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", content = "message")]
pub enum AppError {
    Store(String),
    Serialization(String),
    System(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Store(msg) => write!(f, "Storage error: {}", msg),
            Self::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            Self::System(msg) => write!(f, "System error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct AppStateInner {
    pub app_rules: Vec<AppRule>,
    pub current_presence: Option<PresenceData>,
    pub presence_state: PresenceState,
    pub connection_info: ConnectionInfo,
    pub settings: Settings,
    pub current_client_id: u64,
    pub discord_user: Option<DiscordUser>,
    pub claude_code_status: ClaudeCodeStatus,
}

use crate::services::discord::DiscordHandle;
use std::sync::Arc;
use tauri::Emitter;
use tauri_plugin_store::StoreExt;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<RwLock<AppStateInner>>,
    pub app_handle: tauri::AppHandle,
    pub discord_handle: DiscordHandle,
    pub hook_token: String,
    pub claude_server: crate::services::claude_code_server::ClaudeServerManager,
}

impl AppState {
    pub fn new(
        app_handle: tauri::AppHandle,
        discord_handle: DiscordHandle,
        app_rules: Vec<AppRule>,
        settings: Settings,
        hook_token: String,
        claude_server: crate::services::claude_code_server::ClaudeServerManager,
    ) -> Self {
        let mut claude_code_status = ClaudeCodeStatus::default();
        claude_code_status.endpoint_url =
            crate::domain::claude_code::hook_endpoint_url(settings.claude_code_port);
        if let Ok(path) = crate::services::claude_code_config::resolve_settings_path() {
            claude_code_status.settings_path = path.display().to_string();
            if let Ok(state) = crate::services::claude_code_config::inspect_settings_file(
                &path,
                settings.claude_code_port,
                &hook_token,
            ) {
                claude_code_status.install_state = state;
            }
        }

        let current_client_id = effective_discord_application_id(
            settings.use_custom_discord_application_id,
            &settings.discord_application_id,
        );

        let inner = AppStateInner {
            app_rules,
            current_presence: None,
            presence_state: PresenceState::Disconnected,
            connection_info: ConnectionInfo::default(),
            settings,
            current_client_id,
            discord_user: None,
            claude_code_status,
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
            app_handle,
            discord_handle,
            hook_token,
            claude_server,
        }
    }

    // App Rules Methods
    pub async fn get_app_rules(&self) -> Vec<AppRule> {
        self.inner.read().await.app_rules.clone()
    }

    pub async fn update_app_rule(&self, rule: AppRule) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        if let Some(pos) = inner
            .app_rules
            .iter()
            .position(|r| r.process_name == rule.process_name)
        {
            inner.app_rules[pos] = rule;
            self.save_rules_to_store(&inner.app_rules)?;
        }
        Ok(())
    }

    pub async fn add_app_rule(&self, rule: AppRule) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        if !inner
            .app_rules
            .iter()
            .any(|r| r.process_name == rule.process_name)
        {
            inner.app_rules.push(rule);
            self.save_rules_to_store(&inner.app_rules)?;
        }
        Ok(())
    }

    pub async fn delete_app_rule(&self, process_name: &str) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        inner.app_rules.retain(|r| r.process_name != process_name);
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    pub async fn reset_app_rules_to_defaults(&self) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;
        inner.app_rules = crate::domain::rule::default_app_rules();
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    pub async fn reorder_app_rules(
        &self,
        process_names_order: Vec<String>,
    ) -> Result<(), AppError> {
        let mut inner = self.inner.write().await;

        let mut new_rules = Vec::new();
        // First add rules in the new order
        for name in &process_names_order {
            if let Some(rule) = inner.app_rules.iter().find(|r| &r.process_name == name) {
                new_rules.push(rule.clone());
            }
        }

        // Then append any rules that were missing from the order array
        for rule in &inner.app_rules {
            if !process_names_order.contains(&rule.process_name) {
                new_rules.push(rule.clone());
            }
        }

        inner.app_rules = new_rules;
        self.save_rules_to_store(&inner.app_rules)?;
        Ok(())
    }

    fn save_rules_to_store(&self, rules: &[AppRule]) -> Result<(), AppError> {
        let store = self
            .app_handle
            .store("rules.json")
            .map_err(|e| AppError::Store(e.to_string()))?;
        store.set("app_rules", serde_json::to_value(rules)?);
        store.save().map_err(|e| AppError::Store(e.to_string()))?;
        Ok(())
    }

    // Settings Methods
    pub async fn get_settings(&self) -> Settings {
        self.inner.read().await.settings.clone()
    }

    pub async fn update_settings(&self, settings: Settings) -> Result<(), AppError> {
        let application_id = if settings.use_custom_discord_application_id {
            parse_discord_application_id(&settings.discord_application_id)
                .ok_or_else(|| AppError::System("Invalid Discord Application ID".into()))?
        } else {
            BUILT_IN_CLIENT_ID
        };

        {
            let mut inner = self.inner.write().await;
            let was_enabled = inner.settings.global_enabled;
            let previous_id = effective_discord_application_id(
                inner.settings.use_custom_discord_application_id,
                &inner.settings.discord_application_id,
            );
            let changed_id = previous_id != application_id;

            inner.settings = settings.clone();

            let store = self
                .app_handle
                .store("settings.json")
                .map_err(|e| AppError::Store(e.to_string()))?;
            store.set("config", serde_json::to_value(&settings)?);
            store.save().map_err(|e| AppError::Store(e.to_string()))?;

            if was_enabled && !settings.global_enabled {
                self.discord_handle.send(EngineCommand::ClearActivity);
            } else if !was_enabled && settings.global_enabled && !changed_id {
                if let Some(presence) = &inner.current_presence {
                    self.discord_handle.send(EngineCommand::SetActivity {
                        client_id: inner.current_client_id,
                        data: presence.clone(),
                    });
                }
            }
        }

        let _ = self.app_handle.emit("settings-updated", &settings);
        crate::interface::tray::refresh_tray_from_state(self).await;

        Ok(())
    }

    // State Queries
    pub async fn get_current_presence(&self) -> Option<PresenceData> {
        self.inner.read().await.current_presence.clone()
    }

    pub async fn get_presence_state(&self) -> PresenceState {
        self.inner.read().await.presence_state
    }

    pub async fn get_discord_user(&self) -> Option<DiscordUser> {
        self.inner.read().await.discord_user.clone()
    }

    pub async fn get_connection_status(&self) -> ConnectionInfo {
        self.inner.read().await.connection_info.clone()
    }

    // Engine Helpers
    pub async fn update_connection_status(
        &self,
        is_connected: bool,
    ) -> (bool, bool, PresenceState) {
        let mut inner = self.inner.write().await;
        let mut conn_changed = false;
        let mut state_changed = false;

        if inner.connection_info.connected != is_connected {
            inner.connection_info.connected = is_connected;
            inner.connection_info.state = if is_connected {
                PresenceState::Connected
            } else {
                PresenceState::Disconnected
            };
            conn_changed = true;
        }

        let new_state = inner.connection_info.state;
        if inner.presence_state != new_state {
            inner.presence_state = new_state;
            state_changed = true;
        }

        (conn_changed, state_changed, new_state)
    }

    pub async fn update_presence_data(&self, client_id: u64, new_data: PresenceData) -> bool {
        let mut inner = self.inner.write().await;
        let client_id = if client_id == DEFAULT_CLIENT_ID {
            effective_discord_application_id(
                inner.settings.use_custom_discord_application_id,
                &inner.settings.discord_application_id,
            )
        } else {
            client_id
        };
        let mut changed = false;

        if inner.current_presence.as_ref() != Some(&new_data)
            || inner.current_client_id != client_id
        {
            inner.current_presence = Some(new_data.clone());
            inner.current_client_id = client_id;
            changed = true;
        }

        changed
    }

    // Claude Code Status Helpers
    pub async fn get_claude_code_status(&self) -> ClaudeCodeStatus {
        self.inner.read().await.claude_code_status.clone()
    }

    pub async fn set_claude_server_status(
        &self,
        port: u16,
        listening: bool,
        error: Option<String>,
    ) {
        let mut inner = self.inner.write().await;
        inner.claude_code_status.endpoint_url = crate::domain::claude_code::hook_endpoint_url(port);
        inner.claude_code_status.server_listening = listening;
        inner.claude_code_status.server_error = error;
    }

    pub async fn set_claude_session_snapshot(
        &self,
        active_sessions: usize,
        active_project: Option<String>,
        active_activity: Option<String>,
        sessions: Vec<ClaudeSessionSummary>,
        selected_session_id: Option<String>,
        pinned_session_id: Option<String>,
    ) -> bool {
        let mut inner = self.inner.write().await;
        let status = &mut inner.claude_code_status;
        if status.active_sessions != active_sessions
            || status.active_project != active_project
            || status.active_activity != active_activity
            || status.sessions != sessions
            || status.selected_session_id != selected_session_id
            || status.pinned_session_id != pinned_session_id
        {
            status.active_sessions = active_sessions;
            status.active_project = active_project;
            status.active_activity = active_activity;
            status.sessions = sessions;
            status.selected_session_id = selected_session_id;
            status.pinned_session_id = pinned_session_id;
            true
        } else {
            false
        }
    }

    pub async fn refresh_claude_install_status(&self) -> Result<ClaudeCodeStatus, AppError> {
        let port = self.inner.read().await.settings.claude_code_port;
        let path = crate::services::claude_code_config::resolve_settings_path()
            .map_err(AppError::System)?;
        let install_state = crate::services::claude_code_config::inspect_settings_file(
            &path,
            port,
            &self.hook_token,
        )
        .map_err(AppError::System)?;

        let mut inner = self.inner.write().await;
        inner.claude_code_status.install_state = install_state;
        inner.claude_code_status.settings_path = path.display().to_string();
        inner.claude_code_status.endpoint_url = crate::domain::claude_code::hook_endpoint_url(port);
        Ok(inner.claude_code_status.clone())
    }

    pub async fn sync_claude_server(&self, tx: tokio::sync::mpsc::Sender<EngineEvent>) {
        let (enabled, port, installed) = {
            let inner = self.inner.read().await;
            (
                inner.settings.claude_code_enabled,
                inner.settings.claude_code_port,
                inner.claude_code_status.install_state
                    == crate::domain::claude_code::ClaudeHookInstallState::Installed,
            )
        };
        let should_run = enabled && installed;
        self.claude_server
            .sync(should_run, port, self.hook_token.clone(), tx, self.clone())
            .await;
    }
}
