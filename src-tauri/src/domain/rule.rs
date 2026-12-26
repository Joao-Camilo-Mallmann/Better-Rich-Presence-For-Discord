//! App rules: what the user chose to show for a program.

use serde::{Deserialize, Serialize};

use crate::domain::app_name::normalize_process_name;
use crate::domain::catalog::AppCatalog;
use crate::domain::presence::rule_has_default_text;

/// A rule that maps a running process to a Discord Rich Presence configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRule {
    /// The executable file name to match (e.g., `"code.exe"`).
    pub process_name: String,
    /// Human-readable name shown in the UI (e.g., `"Visual Studio Code"`).
    pub display_name: String,
    /// The "details" line shown on Discord.
    pub details: String,
    /// The "state" line shown on Discord.
    pub state: String,
    /// Asset key for the large image (must match a Discord app asset).
    pub large_image: String,
    /// Whether this rule is currently active.
    pub enabled: bool,
    /// Custom Discord Client ID override for this rule.
    #[serde(default)]
    pub client_id: Option<String>,
    /// This app's own choice for showing window-title text: `Some(true)` shows
    /// it, `Some(false)` hides it, `None` follows `Settings::share_window_titles`.
    #[serde(default)]
    pub share_window_title: Option<bool>,
}

impl AppRule {
    /// Convenience constructor.
    pub fn new(
        process_name: impl Into<String>,
        display_name: impl Into<String>,
        details: impl Into<String>,
        state: impl Into<String>,
        large_image: impl Into<String>,
    ) -> Self {
        Self {
            process_name: process_name.into(),
            display_name: display_name.into(),
            details: details.into(),
            state: state.into(),
            large_image: large_image.into(),
            enabled: true,
            client_id: None,
            share_window_title: None,
        }
    }
}

/// Names the picker gave to these programs while several catalog entries claimed
/// the same executable: `(executable, wrong name)`.
const WRONG_CATALOG_NAMES: [(&str, &str); 2] = [
    ("chrome", "Looker Studio (web)"),
    ("excel", "Excel (Data Analysis)"),
];

/// Gives rules saved with a wrong catalog name the right one, as long as their
/// text is still the default. Returns whether a rule changed.
pub fn repair_catalog_names(rules: &mut [AppRule], catalog: &AppCatalog) -> bool {
    let mut changed = false;
    for rule in rules {
        let process = normalize_process_name(&rule.process_name);
        let has_wrong_name = WRONG_CATALOG_NAMES
            .iter()
            .any(|(exe, wrong)| *exe == process && *wrong == rule.display_name);
        if !has_wrong_name || !rule_has_default_text(&rule.display_name, &rule.details, &rule.state)
        {
            continue;
        }
        let Some(app) = catalog.find_app(&process) else {
            continue;
        };
        rule.display_name = app.name.clone();
        if !rule.details.trim().is_empty() {
            rule.details = app.name.clone();
        }
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    fn picker_rule(process_name: &str, name: &str, state: &str) -> AppRule {
        AppRule::new(process_name, name, name, state, "auto")
    }

    #[test]
    fn untouched_rules_get_the_right_name() {
        let mut rules = vec![
            picker_rule("chrome.exe", "Looker Studio (web)", "Working"),
            picker_rule("excel.exe", "Excel (Data Analysis)", "Working"),
        ];
        assert!(repair_catalog_names(&mut rules, &catalog()));
        assert_eq!(rules[0].display_name, "Google Chrome");
        assert_eq!(rules[0].details, "Google Chrome");
        assert_eq!(rules[0].state, "Working");
        assert_eq!(rules[1].display_name, "Microsoft Excel");
        assert!(!repair_catalog_names(&mut rules, &catalog()));
    }

    #[test]
    fn edited_and_unrelated_rules_stay_as_they_are() {
        let mut rules = vec![
            picker_rule("chrome.exe", "Looker Studio (web)", "Reading the news"),
            picker_rule("chrome.exe", "My browser", "Working"),
            picker_rule("firefox.exe", "Looker Studio (web)", "Working"),
        ];
        let before = format!("{rules:?}");
        assert!(!repair_catalog_names(&mut rules, &catalog()));
        assert_eq!(format!("{rules:?}"), before);
    }
}
