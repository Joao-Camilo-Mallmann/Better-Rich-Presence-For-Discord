//! What the app knows right now: rules, settings, and what is shown. Shared by
//! the engine, the commands and the adapters.

use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::application::discord::{DiscordEvent, DiscordHandle, EngineCommand};
use crate::application::error::AppError;
use crate::application::ports::{ConfigStore, UiEvent, UiNotifier};
use crate::domain::application_id::{
    parse_discord_application_id, BUILT_IN_CLIENT_ID, DEFAULT_CLIENT_ID,
};
use crate::domain::claude_code::{
    hook_endpoint_url, ClaudeCodeStatus, ClaudeHookInstallState, ClaudeSessionSummary,
};
use crate::domain::connection::{ConnectionInfo, DiscordUser, PresenceState};
use crate::domain::presence::PresenceData;
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::tray::format_tray_snapshot;

struct Inner {
    rules: Vec<AppRule>,
    settings: Settings,
    presence: Option<PresenceData>,
    client_id: u64,
    connection: ConnectionInfo,
    discord_user: Option<DiscordUser>,
    claude_code: ClaudeCodeStatus,
}

/// The sessions part of [`ClaudeCodeStatus`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClaudeSessions {
    pub active_sessions: usize,
    pub active_project: Option<String>,
    pub active_activity: Option<String>,
    pub sessions: Vec<ClaudeSessionSummary>,
    pub selected_session_id: Option<String>,
    pub pinned_session_id: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    inner: Arc<RwLock<Inner>>,
    pub discord: DiscordHandle,
    ui: Arc<dyn UiNotifier>,
    config: Arc<dyn ConfigStore>,
}

impl AppState {
    pub fn new(
        rules: Vec<AppRule>,
        settings: Settings,
        discord: DiscordHandle,
        ui: Arc<dyn UiNotifier>,
        config: Arc<dyn ConfigStore>,
    ) -> Self {
        let claude_code = ClaudeCodeStatus {
            endpoint_url: hook_endpoint_url(settings.claude_code_port),
            ..Default::default()
        };
        let inner = Inner {
            rules,
            client_id: settings.shared_client_id(),
            settings,
            presence: None,
            connection: ConnectionInfo::default(),
            discord_user: None,
            claude_code,
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
            discord,
            ui,
            config,
        }
    }

    fn read(&self) -> RwLockReadGuard<'_, Inner> {
        self.inner.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, Inner> {
        self.inner.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells the window or the tray about a change.
    pub fn notify(&self, event: UiEvent) {
        self.ui.notify(event);
    }

    // Rules

    pub fn rules(&self) -> Vec<AppRule> {
        self.read().rules.clone()
    }

    /// Applies an edit of the Apps list (see [`crate::application::rules`]) and
    /// saves the list when the edit says so.
    pub fn edit_rules(&self, edit: impl FnOnce(&mut Vec<AppRule>) -> bool) -> Result<(), AppError> {
        let mut inner = self.write();
        if edit(&mut inner.rules) {
            self.config.save_rules(&inner.rules)?;
        }
        Ok(())
    }

    // Settings

    pub fn settings(&self) -> Settings {
        self.read().settings.clone()
    }

    pub fn update_settings(&self, settings: Settings) -> Result<(), AppError> {
        let client_id = if settings.use_custom_discord_application_id {
            parse_discord_application_id(&settings.discord_application_id)
                .ok_or_else(|| AppError::System("Invalid Discord Application ID".into()))?
        } else {
            BUILT_IN_CLIENT_ID
        };

        {
            let mut inner = self.write();
            let was_sharing = inner.settings.global_enabled;
            let changed_id = inner.settings.shared_client_id() != client_id;
            inner.settings = settings.clone();
            self.config.save_settings(&settings)?;

            if was_sharing && !settings.global_enabled {
                self.discord.send(EngineCommand::ClearActivity);
            } else if !was_sharing && settings.global_enabled && !changed_id {
                if let Some(presence) = &inner.presence {
                    self.discord.send(EngineCommand::SetActivity {
                        client_id: inner.client_id,
                        data: presence.clone(),
                    });
                }
            }
        }

        self.notify(UiEvent::SettingsUpdated(settings));
        self.refresh_tray();
        Ok(())
    }

    // What is shown

    pub fn presence(&self) -> Option<PresenceData> {
        self.read().presence.clone()
    }

    /// Records the presence and tells the window when it changed.
    pub fn set_presence(&self, client_id: u64, presence: &PresenceData) {
        {
            let mut inner = self.write();
            let client_id = if client_id == DEFAULT_CLIENT_ID {
                inner.settings.shared_client_id()
            } else {
                client_id
            };
            if inner.presence.as_ref() == Some(presence) && inner.client_id == client_id {
                return;
            }
            inner.presence = Some(presence.clone());
            inner.client_id = client_id;
        }
        self.notify(UiEvent::PresenceUpdated(presence.clone()));
    }

    pub fn refresh_tray(&self) {
        let snapshot = {
            let inner = self.read();
            format_tray_snapshot(
                inner.settings.global_enabled,
                inner.connection.connected,
                &format!("{:?}", inner.connection.state),
                inner.presence.as_ref().map(|p| p.large_text.as_str()),
            )
        };
        self.notify(UiEvent::Tray(snapshot));
    }

    // Discord connection

    pub fn connection(&self) -> ConnectionInfo {
        self.read().connection.clone()
    }

    pub fn discord_user(&self) -> Option<DiscordUser> {
        self.read().discord_user.clone()
    }

    /// Records whether Discord is reachable. Returns whether that changed.
    pub fn set_connected(&self, connected: bool) -> bool {
        let mut inner = self.write();
        if inner.connection.connected == connected {
            return false;
        }
        inner.connection.connected = connected;
        inner.connection.state = if connected {
            PresenceState::Connected
        } else {
            PresenceState::Disconnected
        };
        true
    }

    pub fn on_discord_event(&self, event: DiscordEvent) {
        let user = match event {
            DiscordEvent::Ready(user) => Some(user),
            DiscordEvent::Lost => None,
        };
        self.write().discord_user = user.clone();
        self.notify(UiEvent::DiscordUser(user));
    }

    // Claude Code

    pub fn claude_code(&self) -> ClaudeCodeStatus {
        self.read().claude_code.clone()
    }

    pub fn notify_claude_code(&self) {
        self.notify(UiEvent::ClaudeCodeStatus(self.claude_code()));
    }

    pub fn set_claude_listener(&self, port: u16, listening: bool, error: Option<String>) {
        {
            let mut inner = self.write();
            inner.claude_code.endpoint_url = hook_endpoint_url(port);
            inner.claude_code.server_listening = listening;
            inner.claude_code.server_error = error;
        }
        self.notify_claude_code();
    }

    /// Where Claude Code keeps its settings, for the Settings page.
    pub fn set_claude_settings_path(&self, port: u16, path: String) {
        let mut inner = self.write();
        inner.claude_code.settings_path = path;
        inner.claude_code.endpoint_url = hook_endpoint_url(port);
    }

    pub fn set_claude_install(&self, install: ClaudeHookInstallState) {
        self.write().claude_code.install_state = install;
    }

    /// Records the live sessions. Returns whether anything changed.
    pub fn set_claude_sessions(&self, sessions: ClaudeSessions) -> bool {
        let mut inner = self.write();
        let status = &mut inner.claude_code;
        let next = ClaudeCodeStatus {
            active_sessions: sessions.active_sessions,
            active_project: sessions.active_project,
            active_activity: sessions.active_activity,
            sessions: sessions.sessions,
            selected_session_id: sessions.selected_session_id,
            pinned_session_id: sessions.pinned_session_id,
            ..status.clone()
        };
        let changed = *status != next;
        *status = next;
        changed
    }
}

#[cfg(test)]
#[path = "../../tests/unit/state/mod.rs"]
pub(crate) mod tests;
