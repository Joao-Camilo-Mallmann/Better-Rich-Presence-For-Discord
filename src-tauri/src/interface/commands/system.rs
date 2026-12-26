use crate::application::error::AppError;
use crate::infrastructure::detection_status::{platform_status, PlatformStatus};
use crate::infrastructure::processes::{running_processes, SystemProcessInfo};

#[tauri::command]
pub async fn get_running_processes() -> Result<Vec<SystemProcessInfo>, AppError> {
    Ok(running_processes())
}

/// Platform and activity-detection status for the Settings page.
#[tauri::command]
pub async fn get_platform_status() -> Result<PlatformStatus, AppError> {
    Ok(platform_status())
}
