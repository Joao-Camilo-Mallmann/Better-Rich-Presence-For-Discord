//! Commands for the Claude Code hook connection.

use tauri::State;
use tokio::sync::mpsc::Sender;

use crate::application::error::AppError;
use crate::application::events::EngineEvent;
use crate::application::state::AppState;
use crate::domain::claude_code::ClaudeCodeStatus;
use crate::infrastructure::claude_code_hooks::ClaudeHooks;

/// The hook installation, listener, and active sessions.
#[tauri::command]
pub async fn get_claude_code_status(
    state: State<'_, AppState>,
    hooks: State<'_, ClaudeHooks>,
) -> Result<ClaudeCodeStatus, AppError> {
    let refreshed = hooks.refresh_install_status();
    let mut status = state.claude_code();
    if let Err(error) = refreshed {
        status.server_error.get_or_insert(error.to_string());
    }
    Ok(status)
}

/// Installs or updates this app's hooks in `~/.claude/settings.json`.
#[tauri::command]
pub async fn connect_claude_code(
    state: State<'_, AppState>,
    hooks: State<'_, ClaudeHooks>,
) -> Result<ClaudeCodeStatus, AppError> {
    hooks.connect().await?;
    Ok(state.claude_code())
}

/// Removes only this app's hooks and forgets the active sessions.
#[tauri::command]
pub async fn disconnect_claude_code(
    state: State<'_, AppState>,
    hooks: State<'_, ClaudeHooks>,
) -> Result<ClaudeCodeStatus, AppError> {
    hooks.disconnect().await?;
    Ok(state.claude_code())
}

/// Pins a chat session, or clears the pin when `session_id` is `None`.
#[tauri::command]
pub async fn select_claude_code_session(
    session_id: Option<String>,
    engine: State<'_, Sender<EngineEvent>>,
) -> Result<(), AppError> {
    let _ = engine
        .send(EngineEvent::SelectClaudeCodeSession(session_id))
        .await;
    Ok(())
}
