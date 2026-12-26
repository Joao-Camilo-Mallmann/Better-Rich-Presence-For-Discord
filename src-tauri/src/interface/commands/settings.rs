use tauri::State;
use tokio::sync::mpsc::Sender;

use crate::application::error::AppError;
use crate::application::events::EngineEvent;
use crate::application::state::AppState;
use crate::domain::settings::Settings;
use crate::infrastructure::autostart::sync_autostart_entry;
use crate::infrastructure::claude_code_hooks::ClaudeHooks;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    Ok(state.settings())
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    hooks: State<'_, ClaudeHooks>,
    engine: State<'_, Sender<EngineEvent>>,
    settings: Settings,
) -> Result<(), AppError> {
    let autostart_enabled = settings.autostart_enabled;
    let changed_id = state.settings().shared_client_id() != settings.shared_client_id();
    state.update_settings(settings)?;

    if changed_id {
        let _ = engine.send(EngineEvent::SharedApplicationIdChanged).await;
    }
    if autostart_enabled {
        sync_autostart_entry();
    }
    hooks.sync_listener().await;
    let _ = engine.send(EngineEvent::ClaudeCodeConfigChanged).await;
    Ok(())
}
