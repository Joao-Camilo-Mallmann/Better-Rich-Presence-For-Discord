//! The app catalog: which executables belong to which app, and which are games.

use std::collections::HashMap;

use serde::Deserialize;

use crate::domain::app_name::normalize_process_name;
use crate::domain::games::GameList;

#[derive(Debug, Deserialize, Clone)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    /// Process names of this app. Empty when the app cannot be told apart from
    /// the program that hosts it, such as a web app in a browser.
    pub executables: Vec<String>,
    /// Discord application registered for this app. `None` uses the shared
    /// build-time Application ID.
    #[serde(default)]
    pub client_id: Option<String>,
    pub category: String,
    pub icon_url: Option<String>,
}

pub struct AppCatalog {
    apps: Vec<AppEntry>,
    /// Normalized executable name to the index of its entry in `apps`.
    by_executable: HashMap<String, usize>,
    games: GameList,
}

impl AppCatalog {
    pub fn from_entries(apps: Vec<AppEntry>) -> Self {
        let mut by_executable = HashMap::new();
        for (index, app) in apps.iter().enumerate() {
            for executable in &app.executables {
                by_executable
                    .entry(normalize_process_name(executable))
                    .or_insert(index);
            }
        }
        Self {
            apps,
            by_executable,
            games: GameList::default(),
        }
    }

    /// Adds the games Discord shows by itself (`assets/games.txt`). An app in
    /// this catalog is never one of them.
    pub fn with_games(mut self, games: &'static str) -> Self {
        self.games = GameList::parse(games, |file| self.find_app(file).is_some());
        self
    }

    /// Whether Discord shows this program by itself. `arguments` is asked for
    /// only when they decide it.
    pub fn is_game(
        &self,
        process_name: &str,
        exe_path: Option<&str>,
        arguments: impl FnOnce() -> Vec<String>,
    ) -> bool {
        self.games.contains(process_name, exe_path, arguments)
    }

    /// See [`GameList::is_game_by_name`].
    pub fn is_game_by_name(&self, process_name: &str) -> Option<bool> {
        self.games.is_game_by_name(process_name)
    }

    pub fn apps(&self) -> &[AppEntry] {
        &self.apps
    }

    /// The app that owns this process name.
    pub fn find_app(&self, process_name: &str) -> Option<&AppEntry> {
        self.by_executable
            .get(&normalize_process_name(process_name))
            .map(|&index| &self.apps[index])
    }

    /// Finds an app by catalog id, else by executable. Mirrors the React
    /// `AppIcon` lookup so a rule image like `firefox` resolves the same way.
    pub fn find_by_id_or_executable(&self, key: &str) -> Option<&AppEntry> {
        let key = key.trim();
        self.apps
            .iter()
            .find(|app| app.id == key)
            .or_else(|| self.find_app(key))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn entry(id: &str, name: &str, category: &str, executables: &[&str]) -> AppEntry {
        AppEntry {
            id: id.to_string(),
            name: name.to_string(),
            executables: executables.iter().map(|e| e.to_string()).collect(),
            client_id: None,
            category: category.to_string(),
            icon_url: None,
        }
    }

    /// A small catalog with the shapes the matching rules care about.
    pub(crate) fn catalog() -> AppCatalog {
        AppCatalog::from_entries(vec![
            entry("lookerstudio", "Looker Studio (web)", "data", &[]),
            entry("make", "Make", "developer", &[]),
            entry(
                "chrome",
                "Google Chrome",
                "browser",
                &["chrome.exe", "chrome"],
            ),
            entry(
                "helium",
                "Helium Browser",
                "browser",
                &["helium.exe", "helium"],
            ),
            entry("edge", "Microsoft Edge", "browser", &["msedge.exe", "edge"]),
            entry(
                "firefox",
                "Firefox",
                "browser",
                &["firefox.exe", "firefox-esr"],
            ),
            entry("torbrowser", "Tor Browser", "browser", &["torbrowser.exe"]),
            entry("excel", "Microsoft Excel", "productivity", &["excel.exe"]),
            entry(
                "teams",
                "Microsoft Teams",
                "communication",
                &["teams.exe", "ms-teams.exe"],
            ),
            entry(
                "powershell",
                "PowerShell",
                "terminal",
                &["powershell.exe", "pwsh.exe"],
            ),
            entry("vim", "Vim", "editor", &["vim.exe", "gvim.exe"]),
            entry("claude_code", "Claude Code", "developer", &["claude-code"]),
        ])
    }

    #[test]
    fn lookup_ignores_case_and_exe() {
        let catalog = catalog();
        for name in ["MSEDGE.EXE", "msedge", " edge "] {
            assert_eq!(catalog.find_app(name).unwrap().id, "edge", "{name}");
        }
        assert!(catalog.find_app("unknown").is_none());
        assert!(catalog.find_app("").is_none());
    }

    #[test]
    fn an_entry_without_executables_is_found_by_id_only() {
        let catalog = catalog();
        assert!(catalog.find_app("make").is_none());
        assert_eq!(
            catalog.find_by_id_or_executable("make").unwrap().name,
            "Make"
        );
    }
}
