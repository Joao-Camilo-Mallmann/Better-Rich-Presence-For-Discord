//! One list of the apps a user can add: installed, running, or both.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::app_name::{normalize_process_name, title_case_process_name};
use crate::domain::catalog::AppCatalog;
use crate::domain::rule_match::Program;

/// An app one source found. There is no field for a path, launch arguments or a
/// platform id on purpose: they can hold personal data and stay in the adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundApp {
    /// The name its process has, or will have.
    pub process_name: String,
    /// The name the system shows for it, when it has one.
    pub display_name: Option<String>,
}

impl FoundApp {
    /// Names a program found at `exe_path`. A browser that runs under another
    /// browser's name (Helium as `chrome.exe`) gets its own.
    pub fn new(
        process_name: &str,
        exe_path: Option<&str>,
        display_name: Option<String>,
        catalog: &AppCatalog,
    ) -> Self {
        let process_name = process_name.trim().to_lowercase();
        let fork = Program::new(&process_name, exe_path, "", &[]).browser_fork(catalog);
        Self {
            process_name: fork.map_or(process_name, str::to_string),
            display_name,
        }
    }
}

/// An app in the picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiscoveredApp {
    /// What a rule for this app is saved with.
    pub process_name: String,
    pub display_name: String,
    pub installed: bool,
    pub running: bool,
}

/// Merges both sources. Apps with the same process name or the same catalog
/// entry are one item, because one rule covers them. The name a running process
/// has is certain, so it wins over an installed entry's.
pub fn merge(
    installed: Vec<FoundApp>,
    running: Vec<FoundApp>,
    catalog: &AppCatalog,
) -> Vec<DiscoveredApp> {
    let mut apps: BTreeMap<String, DiscoveredApp> = BTreeMap::new();
    let found = running
        .into_iter()
        .map(|app| (app, true))
        .chain(installed.into_iter().map(|app| (app, false)));
    for (found, is_running) in found {
        let name = normalize_process_name(&found.process_name);
        if name.is_empty() {
            continue;
        }
        let entry = catalog.find_app(&name);
        let key = entry.map_or(name, |app| format!("catalog:{}", app.id));
        let app = apps.entry(key).or_insert_with(|| DiscoveredApp {
            display_name: entry
                .map(|app| app.name.clone())
                .unwrap_or_else(|| title_case_process_name(&found.process_name)),
            process_name: found.process_name.clone(),
            installed: false,
            running: false,
        });
        app.installed |= !is_running;
        app.running |= is_running;
        // Without a catalog entry the system's own name is the best one.
        if let (None, Some(name)) = (entry, found.display_name) {
            app.display_name = name;
        }
    }
    let mut apps: Vec<DiscoveredApp> = apps.into_values().collect();
    apps.sort_by_cached_key(|app| (app.display_name.to_lowercase(), app.process_name.clone()));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    fn installed(process_name: &str, display_name: &str) -> FoundApp {
        FoundApp::new(
            process_name,
            None,
            Some(display_name.to_string()),
            &catalog(),
        )
    }

    fn running(process_name: &str) -> FoundApp {
        FoundApp::new(process_name, None, None, &catalog())
    }

    /// `process | name | flags` per item.
    fn merged(installed: Vec<FoundApp>, running: Vec<FoundApp>) -> Vec<String> {
        merge(installed, running, &catalog())
            .into_iter()
            .map(|app| {
                let flags = match (app.installed, app.running) {
                    (true, true) => "both",
                    (true, false) => "installed",
                    (false, true) => "running",
                    (false, false) => "neither",
                };
                format!("{} | {} | {flags}", app.process_name, app.display_name)
            })
            .collect()
    }

    #[test]
    fn an_installed_and_running_app_is_one_item() {
        assert_eq!(
            merged(
                vec![installed("firefox.exe", "Firefox Browser")],
                vec![running("firefox.exe")]
            ),
            ["firefox.exe | Firefox | both"]
        );
    }

    #[test]
    fn another_executable_of_the_same_app_is_not_a_second_item() {
        assert_eq!(
            merged(
                vec![installed("teams.exe", "Microsoft Teams classic")],
                vec![running("ms-teams.exe")]
            ),
            ["ms-teams.exe | Microsoft Teams | both"]
        );
    }

    #[test]
    fn unknown_apps_keep_the_name_the_system_shows() {
        assert_eq!(
            merged(
                vec![installed("acme-cad.exe", "ACME CAD 2027")],
                vec![running("acme-cad.exe"), running("my-tool.exe")]
            ),
            [
                "acme-cad.exe | ACME CAD 2027 | both",
                "my-tool.exe | My Tool | running"
            ]
        );
    }

    #[test]
    fn a_process_named_like_a_web_app_is_not_that_app() {
        assert_eq!(
            merged(vec![], vec![running("make")]),
            ["make | Make | running"]
        );
        let app = &merge(vec![], vec![running("lookerstudio")], &catalog())[0];
        assert_eq!(app.display_name, "Lookerstudio");
    }

    #[test]
    fn chrome_and_a_fork_with_its_name_are_two_items() {
        let helium = FoundApp::new(
            "chrome.exe",
            Some(r"C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe"),
            Some("Helium".to_string()),
            &catalog(),
        );
        assert_eq!(helium.process_name, "helium");
        let chrome = FoundApp::new(
            "Chrome.exe",
            Some(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            None,
            &catalog(),
        );
        assert_eq!(
            merged(vec![helium], vec![chrome]),
            [
                "chrome.exe | Google Chrome | running",
                "helium | Helium Browser | installed"
            ]
        );
    }

    #[test]
    fn the_result_does_not_depend_on_the_order_found() {
        let list = || vec![running("vim.exe"), running("code.exe"), running("vim.exe")];
        let reversed = list().into_iter().rev().collect();
        assert_eq!(merged(vec![], list()), merged(vec![], reversed));
        assert_eq!(merged(vec![], list()).len(), 2);
    }
}
