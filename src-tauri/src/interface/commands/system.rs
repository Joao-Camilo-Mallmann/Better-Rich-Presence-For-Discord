use serde::Serialize;
use tauri::State;

use crate::application::error::AppError;
use crate::application::state::AppState;
use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::{merge, DiscoveredApp, FoundApp};
use crate::infrastructure::detection_status::{platform_status, PlatformStatus};
use crate::infrastructure::installed_apps::InstalledApps;
use crate::infrastructure::processes::running_programs;

/// The apps a user can add.
#[derive(Debug, Serialize)]
pub struct Discovery {
    pub apps: Vec<DiscoveredApp>,
    /// Why `apps` holds only running ones.
    pub installed_error: Option<&'static str>,
}

/// Every app in one list. While games are not left to Discord they are apps like
/// any other.
fn list_apps(
    installed: Vec<FoundApp>,
    catalog: &AppCatalog,
    state: &AppState,
) -> Vec<DiscoveredApp> {
    let mut apps = merge(installed, running_programs(catalog), catalog);
    if !state.settings().let_discord_show_games {
        apps.iter_mut().for_each(|app| app.game = false);
    }
    apps
}

/// Running apps only: fast, for the time until [`discover_applications`] is done.
#[tauri::command]
pub async fn get_running_processes(
    installed: State<'_, InstalledApps>,
    state: State<'_, AppState>,
) -> Result<Vec<DiscoveredApp>, AppError> {
    Ok(list_apps(Vec::new(), installed.catalog(), &state))
}

/// Installed and running apps in one list.
#[tauri::command]
pub async fn discover_applications(
    installed: State<'_, InstalledApps>,
    state: State<'_, AppState>,
) -> Result<Discovery, AppError> {
    let found = installed.list().await;
    let installed_error = match found {
        Some(_) => None,
        None => Some("Installed apps could not be listed. Only running apps are shown."),
    };
    Ok(Discovery {
        apps: list_apps(found.unwrap_or_default(), installed.catalog(), &state),
        installed_error,
    })
}

/// What the user has to know about this start, such as settings that could not be read.
pub struct StartupNotices(pub Vec<String>);

#[tauri::command]
pub async fn get_startup_notices(
    notices: State<'_, StartupNotices>,
) -> Result<Vec<String>, AppError> {
    Ok(notices.0.clone())
}

/// Platform and activity-detection status for the Settings page.
#[tauri::command]
pub async fn get_platform_status() -> Result<PlatformStatus, AppError> {
    Ok(platform_status())
}
