//! Composition root: builds the adapters and connects them to the use cases.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interface;

use std::sync::Arc;

use tauri::{Manager, Runtime};
use tokio::sync::mpsc;

use crate::application::discord::{discord_channel, EngineCommand};
use crate::application::engine::PresenceEngine;
use crate::application::events::EngineEvent;
use crate::application::ports::ConfigStore;
use crate::application::state::AppState;
use crate::application::update::UpdateService;
use crate::application::watcher;
use crate::domain::catalog::AppCatalog;
use crate::domain::rule::{
    default_app_rules, ensure_claude_code_rule, repair_catalog_names, AppRule,
};
use crate::domain::settings::Settings;
use crate::domain::update::{next_check_delay, CheckOutcome, STARTUP_CHECK_DELAY};
use crate::infrastructure::activity::activity_source;
use crate::infrastructure::catalog::load_catalog;
use crate::infrastructure::claude_code_config::{generate_hook_token, is_valid_hook_token};
use crate::infrastructure::claude_code_hooks::ClaudeHooks;
use crate::infrastructure::installed_apps::InstalledApps;
use crate::infrastructure::lookups::SystemLookups;
use crate::infrastructure::store::TauriConfigStore;
use crate::infrastructure::updater::{StoredDismissedVersion, TauriUpdateSource};
use crate::infrastructure::{autostart, discord, logger};
use crate::interface::commands;
use crate::interface::commands::system::StartupNotices;
use crate::interface::tray::restore_main_window;
use crate::interface::ui_notifier::TauriUiNotifier;
use crate::interface::update::{AppUpdateService, TauriUpdateNotifier};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // First, so a second start ends before it sets anything up.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !domain::startup::should_start_minimized(args) {
                interface::tray::restore_main_window(app);
            }
        }))
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .setup(|app| {
            logger::init(app.handle().clone());
            show_main_window(app);
            autostart::sync_autostart_entry();
            start(app)
        })
        .invoke_handler(tauri::generate_handler![
            commands::presence::get_current_presence,
            commands::presence::get_presence_state,
            commands::presence::get_discord_user,
            commands::presence::get_connection_status,
            commands::rules::get_app_rules,
            commands::rules::preview_app_rule,
            commands::rules::update_app_rule,
            commands::rules::add_app_rule,
            commands::rules::delete_app_rule,
            commands::rules::reset_app_rules_to_defaults,
            commands::rules::reorder_app_rules,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::system::get_running_processes,
            commands::system::discover_applications,
            commands::system::get_platform_status,
            commands::system::get_startup_notices,
            commands::claude_code::get_claude_code_status,
            commands::claude_code::connect_claude_code,
            commands::claude_code::disconnect_claude_code,
            commands::claude_code::select_claude_code_session,
            interface::update::get_update_status,
            interface::update::check_for_updates,
            interface::update::install_update,
            interface::update::dismiss_update,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().unwrap();
                api.prevent_close();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                log::info!("Application exiting, cleanly disconnecting Discord RPC...");
                state.discord.send(EngineCommand::Disconnect);
            }
        }
    });
}

/// The window starts hidden in `tauri.conf.json`, so `--minimized` launches never
/// flash; every other launch shows it. It draws its own title bar.
fn show_main_window(app: &tauri::App) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_decorations(false);
        if !domain::startup::should_start_minimized(std::env::args()) {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

/// Loads what was saved, connects the parts and starts them.
fn start(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle();
    let catalog = Arc::new(load_catalog());
    let store = Arc::new(TauriConfigStore::open(handle.clone()));
    let settings = load_settings(&store);
    let rules = load_rules(&store, &catalog);
    let hook_token = load_hook_token(&store);
    let notices = store.notices();
    if !notices.is_empty() {
        // Also on a minimized start: the next one is normal and has nothing to say.
        restore_main_window(handle);
    }
    app.manage(StartupNotices(notices));

    interface::tray::setup_tray(app, settings.global_enabled)?;

    // The state exists before the Discord thread that reports to it.
    let (discord_handle, discord_link) = discord_channel();
    let state = AppState::new(
        rules,
        settings,
        discord_handle,
        Arc::new(TauriUiNotifier(handle.clone())),
        store,
    );
    let events = state.clone();
    discord::start(
        discord_link,
        Arc::new(move |event| events.on_discord_event(event)),
    );

    let (engine, engine_events) = mpsc::channel::<EngineEvent>(100);
    let hooks = ClaudeHooks::new(hook_token, state.clone(), engine.clone());
    let _ = hooks.refresh_install_status();
    app.manage(state.clone());
    app.manage(engine.clone());
    app.manage(hooks.clone());
    app.manage(InstalledApps::new(catalog.clone()));

    let (watched_state, watched_catalog) = (state.clone(), catalog.clone());
    tauri::async_runtime::spawn(async move {
        // Built in the task: finding out how to detect windows runs desktop tools
        // on Linux, which must not hold up the window and the tray.
        let source = activity_source(watched_catalog);
        watcher::watch(source, watched_state, engine).await;
    });
    tauri::async_runtime::spawn(async move { hooks.sync_listener().await });
    let presence_engine = PresenceEngine::new(state.clone(), catalog, SystemLookups, || {
        chrono::Utc::now().timestamp()
    });
    tauri::async_runtime::spawn(presence_engine.run(engine_events));

    let updates: AppUpdateService = Arc::new(UpdateService::new(
        app.package_info().version.to_string(),
        TauriUpdateSource::new(handle.clone()),
        TauriUpdateNotifier(handle.clone()),
        StoredDismissedVersion(handle.clone()),
    ));
    app.manage(updates.clone());
    if !tauri::is_dev() {
        tauri::async_runtime::spawn(run_update_checks(updates, state));
    }
    Ok(())
}

/// The saved settings. Called before `load_rules`, which saves a first app list.
fn load_settings<R: Runtime>(store: &TauriConfigStore<R>) -> Settings {
    store.load_settings().unwrap_or_else(|| {
        let has_app_list = store.has_rules();
        // A file that cannot be read belongs to someone who already uses the app.
        let mut settings = Settings::when_none_saved(has_app_list || store.has_unreadable());
        if !has_app_list {
            // Otherwise a guide left halfway would not open again.
            let _ = store.save_settings(&settings);
        }
        if store.settings_locked() {
            // Share could not be turned off until the next start.
            settings.global_enabled = false;
        }
        settings
    })
}

/// The saved rules, with the Claude Code entry and corrected catalog names.
fn load_rules<R: Runtime>(store: &TauriConfigStore<R>, catalog: &AppCatalog) -> Vec<AppRule> {
    let mut rules = store.load_rules().unwrap_or_else(default_app_rules);
    let added = ensure_claude_code_rule(&mut rules);
    let repaired = repair_catalog_names(&mut rules, catalog);
    if added || repaired || !store.has_rules() {
        let _ = store.save_rules(&rules);
    }
    rules
}

fn load_hook_token<R: Runtime>(store: &TauriConfigStore<R>) -> String {
    store
        .load_hook_token()
        .filter(|token| is_valid_hook_token(token))
        .unwrap_or_else(|| {
            let token = generate_hook_token();
            let _ = store.save_hook_token(&token);
            token
        })
}

/// Checks for updates for as long as the app runs, while the setting is on.
async fn run_update_checks(updates: AppUpdateService, state: AppState) {
    let mut delay = STARTUP_CHECK_DELAY;
    loop {
        tokio::time::sleep(delay).await;
        let outcome = if state.settings().update_check_enabled {
            updates.check_automatically().await
        } else {
            CheckOutcome::Skipped
        };
        delay = next_check_delay(outcome);
    }
}
