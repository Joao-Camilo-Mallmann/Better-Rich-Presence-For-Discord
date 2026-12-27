//! Rules and settings on disk, through `tauri-plugin-store`.

use serde::de::DeserializeOwned;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

use crate::application::error::AppError;
use crate::application::ports::ConfigStore;
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;

const SETTINGS: (&str, &str) = ("settings.json", "config");
const RULES: (&str, &str) = ("rules.json", "app_rules");
const HOOK_TOKEN: (&str, &str) = ("settings.json", "claude_code_hook_token");

pub struct TauriConfigStore(pub AppHandle);

impl TauriConfigStore {
    fn load<T: DeserializeOwned>(&self, (file, key): (&str, &str)) -> Option<T> {
        let value = self.0.store(file).ok()?.get(key)?;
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
            .0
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
        self.0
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

impl ConfigStore for TauriConfigStore {
    fn save_rules(&self, rules: &[AppRule]) -> Result<(), AppError> {
        self.save(RULES, rules)
    }

    fn save_settings(&self, settings: &Settings) -> Result<(), AppError> {
        self.save(SETTINGS, settings)
    }
}
