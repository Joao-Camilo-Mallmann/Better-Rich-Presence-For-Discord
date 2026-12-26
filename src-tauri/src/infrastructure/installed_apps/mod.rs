//! Finds installed apps, so one can be added before it runs.
//!
//! Paths, launch arguments and platform ids can hold personal data (a user
//! name, an address). They never leave this module: callers get names, and the
//! log gets counts.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::timeout;

use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::FoundApp;

// The readers are pure, so their tests run on every system.
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod desktop_entry;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod shortcut;
#[cfg(target_os = "windows")]
mod windows;

const TIMEOUT: Duration = Duration::from_secs(10);

type Found = Option<Result<Vec<FoundApp>, ()>>;

/// Searches for installed apps, one search at a time. The search cannot be
/// stopped, so a caller that asks while one runs waits for that one.
#[derive(Clone)]
pub struct InstalledApps {
    catalog: Arc<AppCatalog>,
    search: Arc<Mutex<Option<watch::Receiver<Found>>>>,
    find: fn(&AppCatalog) -> Result<Vec<FoundApp>, String>,
}

impl InstalledApps {
    pub fn new(catalog: Arc<AppCatalog>) -> Self {
        Self::with(catalog, find)
    }

    fn with(
        catalog: Arc<AppCatalog>,
        find: fn(&AppCatalog) -> Result<Vec<FoundApp>, String>,
    ) -> Self {
        Self {
            catalog,
            search: Arc::default(),
            find,
        }
    }

    pub fn catalog(&self) -> &AppCatalog {
        &self.catalog
    }

    /// `None` when the search failed or takes too long.
    pub async fn list(&self) -> Option<Vec<FoundApp>> {
        let mut search = self.current_search();
        let found = timeout(TIMEOUT, search.wait_for(Option::is_some)).await;
        match found {
            Ok(Ok(found)) => found.clone()?.ok(),
            _ => {
                log::warn!("The search for installed apps gave no result");
                None
            }
        }
    }

    fn current_search(&self) -> watch::Receiver<Found> {
        let mut current = self.search.lock().unwrap_or_else(PoisonError::into_inner);
        // A search that crashed has no result and nobody left to send one.
        let is_running = |search: &&watch::Receiver<Found>| {
            search.has_changed().is_ok() && search.borrow().is_none()
        };
        if let Some(running) = current.as_ref().filter(is_running) {
            return running.clone();
        }
        let (sender, receiver) = watch::channel(None);
        *current = Some(receiver.clone());
        let catalog = Arc::clone(&self.catalog);
        let find = self.find;
        // A thread of its own: on Windows it needs its own COM apartment.
        std::thread::spawn(move || {
            let found = find(&catalog);
            match &found {
                Ok(apps) => log::debug!("Found {} installed apps", apps.len()),
                // The reason is an error code; it names no file.
                Err(reason) => log::warn!("Installed apps could not be listed: {reason}"),
            }
            let _ = sender.send(Some(found.map_err(|_| ())));
        });
        receiver
    }
}

#[cfg(target_os = "windows")]
use self::windows::find;

#[cfg(target_os = "linux")]
use self::linux::find;

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn find(_catalog: &AppCatalog) -> Result<Vec<FoundApp>, String> {
    Err("not supported on this system".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn apps(find: fn(&AppCatalog) -> Result<Vec<FoundApp>, String>) -> InstalledApps {
        InstalledApps::with(Arc::new(AppCatalog::from_entries(Vec::new())), find)
    }

    #[tokio::test]
    async fn two_requests_share_one_search() {
        static SEARCHES: AtomicUsize = AtomicUsize::new(0);
        let apps = apps(|_| {
            SEARCHES.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(100));
            Ok(Vec::new())
        });
        let (first, second) = tokio::join!(apps.list(), apps.list());
        assert_eq!((first, second), (Some(Vec::new()), Some(Vec::new())));
        assert_eq!(SEARCHES.load(Ordering::SeqCst), 1);
        // A later request searches again: something may have been installed.
        apps.list().await;
        assert_eq!(SEARCHES.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_search_that_crashed_does_not_block_the_next_one() {
        static SEARCHES: AtomicUsize = AtomicUsize::new(0);
        let apps = apps(|_| {
            if SEARCHES.fetch_add(1, Ordering::SeqCst) == 0 {
                // Ends the thread without a result and without test output.
                std::panic::resume_unwind(Box::new("crash"));
            }
            Ok(Vec::new())
        });
        assert_eq!(apps.list().await, None);
        assert_eq!(apps.list().await, Some(Vec::new()));
    }

    #[tokio::test]
    async fn a_failed_search_is_reported() {
        assert_eq!(apps(|_| Err("0x80004005".to_string())).list().await, None);
    }

    #[test]
    fn this_system_can_be_searched() {
        let catalog = crate::infrastructure::catalog::load_catalog();
        let found = find(&catalog).expect("installed apps can be listed");
        for app in &found {
            assert!(!app.process_name.contains(['/', '\\']), "a path leaked");
            assert_eq!(app.process_name, app.process_name.to_lowercase());
        }
    }
}
