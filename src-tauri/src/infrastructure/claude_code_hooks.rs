//! Connects Claude Code: its hook settings file and the listener for its events.

use tokio::sync::mpsc::Sender;

use crate::application::error::AppError;
use crate::application::events::EngineEvent;
use crate::application::state::{AppState, ClaudeSessions};
use crate::domain::claude_code::ClaudeHookInstallState;
use crate::infrastructure::claude_code_config as config;
use crate::infrastructure::claude_code_server::ClaudeServerManager;

#[derive(Clone)]
pub struct ClaudeHooks {
    server: ClaudeServerManager,
    token: String,
    state: AppState,
    engine: Sender<EngineEvent>,
}

impl ClaudeHooks {
    pub fn new(token: String, state: AppState, engine: Sender<EngineEvent>) -> Self {
        Self {
            server: ClaudeServerManager::default(),
            token,
            state,
            engine,
        }
    }

    /// Reads whether the hooks are installed and records it in the state.
    pub fn refresh_install_status(&self) -> Result<(), AppError> {
        let port = self.state.settings().claude_code_port;
        let path = config::resolve_settings_path().map_err(AppError::System)?;
        // Before reading the file: the page shows the path also when it is broken.
        self.state
            .set_claude_settings_path(port, path.display().to_string());
        let install =
            config::inspect_settings_file(&path, port, &self.token).map_err(AppError::System)?;
        self.state.set_claude_install(install);
        Ok(())
    }

    /// Listens only while the integration is on and its hooks are installed.
    pub async fn sync_listener(&self) {
        let settings = self.state.settings();
        let installed = self.state.claude_code().install_state == ClaudeHookInstallState::Installed;
        let state = self.state.clone();
        self.server
            .sync(
                settings.claude_code_enabled && installed,
                settings.claude_code_port,
                &self.token,
                &self.engine,
                |port, listening, error| state.set_claude_listener(port, listening, error),
            )
            .await;
    }

    pub async fn connect(&self) -> Result<(), AppError> {
        let port = self.state.settings().claude_code_port;
        let path = config::resolve_settings_path().map_err(AppError::System)?;
        config::install_hooks_at(&path, port, &self.token).map_err(AppError::System)?;
        self.refresh_install_status()?;
        self.sync_listener().await;
        self.state.notify_claude_code();
        Ok(())
    }

    pub async fn disconnect(&self) -> Result<(), AppError> {
        let port = self.state.settings().claude_code_port;
        let state = self.state.clone();
        self.server
            .stop(port, |port, listening, error| {
                state.set_claude_listener(port, listening, error)
            })
            .await;

        let path = config::resolve_settings_path().map_err(AppError::System)?;
        config::remove_hooks_at(&path).map_err(AppError::System)?;

        let _ = self.engine.send(EngineEvent::ClaudeCodeDisconnected).await;
        self.state.set_claude_sessions(ClaudeSessions::default());
        self.refresh_install_status()?;
        self.state.notify_claude_code();
        Ok(())
    }
}
