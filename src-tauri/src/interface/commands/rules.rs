use tauri::State;
use tokio::sync::mpsc::Sender;

use crate::application::error::AppError;
use crate::application::events::EngineEvent;
use crate::application::rules;
use crate::application::state::AppState;
use crate::domain::application_id::is_built_in;
use crate::domain::rule::{default_app_rules, AppRule};
use crate::domain::rule_preview::{preview_rule, RulePreview};
use crate::infrastructure::installed_apps::InstalledApps;

type Engine<'a> = State<'a, Sender<EngineEvent>>;

/// Edits the list and lets the engine re-evaluate: rule order and switches
/// decide whether Claude Code outranks the current app.
async fn edit(
    state: &AppState,
    engine: &Sender<EngineEvent>,
    change: impl FnOnce(&mut Vec<AppRule>) -> bool,
) -> Result<(), AppError> {
    state.edit_rules(change)?;
    let _ = engine.send(EngineEvent::ConfigChanged).await;
    Ok(())
}

#[tauri::command]
pub async fn get_app_rules(state: State<'_, AppState>) -> Result<Vec<AppRule>, AppError> {
    Ok(state.rules())
}

/// How a rule that is being edited would look on Discord. Saves nothing.
#[tauri::command]
pub async fn preview_app_rule(
    state: State<'_, AppState>,
    installed: State<'_, InstalledApps>,
    rule: AppRule,
) -> Result<Option<RulePreview>, AppError> {
    let settings = state.settings();
    Ok(preview_rule(
        rule,
        installed.catalog(),
        &settings,
        |own_id| is_built_in(own_id.or(settings.shared_client_id())),
    ))
}

#[tauri::command]
pub async fn update_app_rule(
    state: State<'_, AppState>,
    engine: Engine<'_>,
    rule: AppRule,
) -> Result<(), AppError> {
    edit(&state, &engine, |list| rules::update(list, rule)).await
}

#[tauri::command]
pub async fn add_app_rule(
    state: State<'_, AppState>,
    engine: Engine<'_>,
    rule: AppRule,
) -> Result<(), AppError> {
    edit(&state, &engine, |list| rules::add(list, rule)).await
}

#[tauri::command]
pub async fn delete_app_rule(
    state: State<'_, AppState>,
    engine: Engine<'_>,
    process_name: String,
) -> Result<(), AppError> {
    edit(&state, &engine, |list| rules::delete(list, &process_name)).await
}

#[tauri::command]
pub async fn reset_app_rules_to_defaults(
    state: State<'_, AppState>,
    engine: Engine<'_>,
) -> Result<(), AppError> {
    edit(&state, &engine, |list| {
        *list = default_app_rules();
        true
    })
    .await
}

#[tauri::command]
pub async fn reorder_app_rules(
    state: State<'_, AppState>,
    engine: Engine<'_>,
    process_names_order: Vec<String>,
) -> Result<(), AppError> {
    edit(&state, &engine, |list| {
        rules::reorder(list, &process_names_order)
    })
    .await
}
