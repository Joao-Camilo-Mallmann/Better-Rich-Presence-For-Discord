//! Which window is current and how long the user has been idle, per system.

use std::sync::Arc;

use crate::application::watcher::ActivitySource;
use crate::domain::catalog::AppCatalog;

#[cfg(target_os = "linux")]
pub mod linux;
// Pure parsers: their tests run on every system.
#[cfg(all(test, not(target_os = "linux")))]
#[allow(dead_code)]
#[path = "linux/parsers.rs"]
mod linux_parsers;
#[cfg(target_os = "windows")]
pub mod windows;

/// The detection for the system this build runs on.
#[cfg(target_os = "windows")]
pub fn activity_source(catalog: Arc<AppCatalog>) -> impl ActivitySource {
    windows::WindowsActivity::new(catalog)
}

#[cfg(target_os = "linux")]
pub fn activity_source(catalog: Arc<AppCatalog>) -> impl ActivitySource {
    linux::LinuxDetector::new(catalog)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn activity_source(_catalog: Arc<AppCatalog>) -> impl ActivitySource {
    use crate::application::watcher::Activity;
    use crate::domain::games::GameProcess;
    use crate::domain::rule::AppRule;
    use crate::domain::settings::Settings;
    use crate::infrastructure::detection_status::{self, DetectionStatus};

    struct Unsupported;
    impl ActivitySource for Unsupported {
        fn poll(&mut self, _rules: &[AppRule], _settings: &Settings) -> Activity {
            Activity::default()
        }

        fn is_running(&mut self, _game: GameProcess) -> bool {
            false
        }
    }
    detection_status::set(DetectionStatus {
        hint: Some("Activity detection is not supported on this operating system yet.".to_string()),
        ..Default::default()
    });
    Unsupported
}
