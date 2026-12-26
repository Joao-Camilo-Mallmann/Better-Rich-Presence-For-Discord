use tauri::State;

use crate::application::error::AppError;
use crate::application::state::AppState;
use crate::domain::connection::{ConnectionInfo, DiscordUser, PresenceState};
use crate::domain::presence::PresenceData;

#[tauri::command]
pub async fn get_current_presence(
    state: State<'_, AppState>,
) -> Result<Option<PresenceData>, AppError> {
    Ok(state.presence())
}

#[tauri::command]
pub async fn get_presence_state(state: State<'_, AppState>) -> Result<PresenceState, AppError> {
    Ok(state.connection().state)
}

#[tauri::command]
pub async fn get_discord_user(state: State<'_, AppState>) -> Result<Option<DiscordUser>, AppError> {
    Ok(state.discord_user())
}

#[tauri::command]
pub async fn get_connection_status(state: State<'_, AppState>) -> Result<ConnectionInfo, AppError> {
    Ok(state.connection())
}
