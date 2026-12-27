//! Rules and settings on disk, through `tauri-plugin-store`.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use tauri::{AppHandle, Runtime, Wry};
use tauri_plugin_store::{resolve_store_path, Error, StoreBuilder, StoreExt};

use crate::application::error::AppError;
use crate::application::ports::ConfigStore;
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;

const SETTINGS: (&str, &str) = ("settings.json", "config");
const RULES: (&str, &str) = ("rules.json", "app_rules");
const HOOK_TOKEN: (&str, &str) = ("settings.json", "claude_code_hook_token");

/// How often a file is read before it counts as unreadable: an antivirus, a backup
/// or a closing copy of the app may be using it for a moment.
const READ_ATTEMPTS: u32 = 20;
const READ_RETRY_DELAY: Duration = Duration::from_millis(100);

/// A file that exists but could not be read at startup.
struct Unreadable {
    file: &'static str,
    /// Where its content was kept. Without that, nothing is written to the file.
    copy: Option<PathBuf>,
}

/// Makes sure that a file the plugin cannot read is not written over.
fn protect_unreadable<R: Runtime>(app: &AppHandle<R>, file: &'static str) -> Option<Unreadable> {
    let store = app.store(file).ok()?;
    let mut attempt = 1;
    let error = loop {
        match store.reload() {
            Ok(()) => return None,
            Err(Error::Io(e)) if e.kind() == ErrorKind::NotFound => return None,
            Err(e) if attempt == READ_ATTEMPTS => break e,
            Err(_) => {
                attempt += 1;
                std::thread::sleep(READ_RETRY_DELAY);
            }
        }
    };
    let copy = match error {
        Error::Deserialize(_) => resolve_store_path(app, file)
            .ok()
            .and_then(|path| set_aside(&path)),
        // In use by another program, so most likely fine at the next start.
        _ => None,
    };
    // Neither the error nor the folder: they can hold saved text and the user's name.
    match copy.as_ref().and_then(|copy| copy.file_name()) {
        Some(name) => log::warn!("{file} is damaged, kept as {}", name.display()),
        None => {
            log::warn!("{file} could not be read, left as it is until the next start");
            // The plugin serializes before it writes, so this stops every save,
            // also the one when the app closes.
            let _ = StoreBuilder::new(app, file)
                .create_new()
                .serialize(|_| Err("the file could not be read at startup".into()))
                .build();
        }
    }
    Some(Unreadable { file, copy })
}

/// Keeps a damaged file under a free name next to it.
fn set_aside(path: &Path) -> Option<PathBuf> {
    let stem = path.file_stem()?.to_str()?;
    let copy = (1..)
        .map(|n| path.with_file_name(format!("{stem}.unreadable-{n}.json")))
        .find(|copy| !copy.exists())?;
    // A program that has the file open can forbid to move it and still let others read it.
    std::fs::rename(path, &copy)
        .or_else(|_| std::fs::copy(path, &copy).map(drop))
        .ok()?;
    Some(copy)
}

pub struct TauriConfigStore<R: Runtime = Wry> {
    app: AppHandle<R>,
    unreadable: Vec<Unreadable>,
}

impl<R: Runtime> TauriConfigStore<R> {
    /// Opens both files. Has to come before anything else that opens them: the
    /// plugin ignores a file it cannot read, and then writes over it.
    pub fn open(app: AppHandle<R>) -> Self {
        let unreadable = [SETTINGS.0, RULES.0]
            .into_iter()
            .filter_map(|file| protect_unreadable(&app, file))
            .collect();
        Self { app, unreadable }
    }

    /// Whether there is a file that could not be read.
    pub fn has_unreadable(&self) -> bool {
        !self.unreadable.is_empty()
    }

    /// Whether settings cannot be saved until the next start.
    pub fn settings_locked(&self) -> bool {
        self.unreadable
            .iter()
            .any(|u| u.file == SETTINGS.0 && u.copy.is_none())
    }

    /// What to tell the user about the files that could not be read.
    pub fn notices(&self) -> Vec<String> {
        let notice = |unreadable: &Unreadable| {
            let (what, sharing) = match unreadable.file {
                file if file == SETTINGS.0 => ("settings", " Sharing is off until then."),
                _ => ("app list", ""),
            };
            match &unreadable.copy {
                Some(copy) => format!(
                    "Your {what} could not be read, so the app started with the default {what}. \
                     The old file was kept here: {}",
                    copy.display()
                ),
                None => format!(
                    "Your {what} could not be read. Another program may be using the file. \
                     It was left as it is, and changes to your {what} cannot be saved now. \
                     Quit from the tray menu and open the app again to get your {what} back.{sharing}"
                ),
            }
        };
        self.unreadable.iter().map(notice).collect()
    }

    fn load<T: DeserializeOwned>(&self, (file, key): (&str, &str)) -> Option<T> {
        let value = self.app.store(file).ok()?.get(key)?;
        serde_json::from_value(value).ok()
    }

    /// Writes a value, or leaves the old one in place when that fails.
    fn save<T: Serialize + ?Sized>(
        &self,
        (file, key): (&str, &str),
        value: &T,
    ) -> Result<(), AppError> {
        let value =
            serde_json::to_value(value).map_err(|e| AppError::Serialization(e.to_string()))?;
        let store = self
            .app
            .store(file)
            .map_err(|e| AppError::Store(e.to_string()))?;
        let before = store.get(key);
        store.set(key, value);
        store.save().map_err(|e| {
            // The store writes what it holds once more when the app closes. The
            // user was told that nothing changed, so the change must not be in it.
            match before {
                Some(value) => store.set(key, value),
                None => {
                    store.delete(key);
                }
            }
            AppError::Store(e.to_string())
        })
    }

    /// The saved settings, or `None` when there are none that can be read.
    pub fn load_settings(&self) -> Option<Settings> {
        self.load(SETTINGS)
    }

    /// Whether a list was saved, readable or not. A list that cannot be read is
    /// left on disk until the user edits the rules.
    pub fn has_rules(&self) -> bool {
        let (file, key) = RULES;
        self.app
            .store(file)
            .is_ok_and(|store| store.get(key).is_some())
    }

    /// The saved rules, or `None` when there are none that can be read.
    pub fn load_rules(&self) -> Option<Vec<AppRule>> {
        self.load(RULES)
    }

    pub fn load_hook_token(&self) -> Option<String> {
        self.load(HOOK_TOKEN)
    }

    pub fn save_hook_token(&self, token: &str) -> Result<(), AppError> {
        self.save(HOOK_TOKEN, token)
    }
}

impl<R: Runtime> ConfigStore for TauriConfigStore<R> {
    fn save_rules(&self, rules: &[AppRule]) -> Result<(), AppError> {
        self.save(RULES, rules)
    }

    fn save_settings(&self, settings: &Settings) -> Result<(), AppError> {
        self.save(SETTINGS, settings)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/store/mod.rs"]
mod tests;
