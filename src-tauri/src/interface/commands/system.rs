use serde::Serialize;
use tauri::State;

use crate::application::error::AppError;
use crate::domain::discovery::{merge, DiscoveredApp};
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

/// Running apps only: fast, for the time until [`discover_applications`] is done.
#[tauri::command]
pub async fn get_running_processes(
    installed: State<'_, InstalledApps>,
) -> Result<Vec<DiscoveredApp>, AppError> {
    let catalog = installed.catalog();
    Ok(merge(Vec::new(), running_programs(catalog), catalog))
}

/// Installed and running apps in one list.
#[tauri::command]
pub async fn discover_applications(
    installed: State<'_, InstalledApps>,
) -> Result<Discovery, AppError> {
    let found = installed.list().await;
    let catalog = installed.catalog();
    let installed_error = match found {
        Some(_) => None,
        None => Some("Installed apps could not be listed. Only running apps are shown."),
    };
    Ok(Discovery {
        apps: merge(
            found.unwrap_or_default(),
            running_programs(catalog),
            catalog,
        ),
        installed_error,
    })
}

/// Platform and activity-detection status for the Settings page.
#[tauri::command]
pub async fn get_platform_status() -> Result<PlatformStatus, AppError> {
    Ok(platform_status())
}
