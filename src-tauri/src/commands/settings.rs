use crate::models::types::{
    effective_discord_application_id, AppError, AppState, EngineEvent, Settings,
};
use tauri::State;
use tokio::sync::mpsc::Sender;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    Ok(state.get_settings().await)
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    tx: State<'_, Sender<EngineEvent>>,
    settings: Settings,
) -> Result<(), AppError> {
    let autostart_enabled = settings.autostart_enabled;
    let current = state.get_settings().await;
    let previous_application_id = effective_discord_application_id(
        current.use_custom_discord_application_id,
        &current.discord_application_id,
    );
    let next_application_id = effective_discord_application_id(
        settings.use_custom_discord_application_id,
        &settings.discord_application_id,
    );

    state.update_settings(settings).await?;

    if previous_application_id != next_application_id {
        let _ = tx.send(EngineEvent::SharedApplicationIdChanged).await;
    }

    if autostart_enabled {
        crate::infrastructure::autostart::sync_autostart_entry();
    }
    state.sync_claude_server(tx.inner().clone()).await;
    let _ = tx.send(EngineEvent::ClaudeCodeConfigChanged).await;
    Ok(())
}
