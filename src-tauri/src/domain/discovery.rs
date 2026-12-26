//! One list of the apps a user can add: installed, running, or both.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::app_name::{is_own_process, normalize_process_name, title_case_process_name};
use crate::domain::catalog::AppCatalog;
use crate::domain::rule_match::Program;

/// Discord's own entry in the catalog.
const DISCORD_ID: &str = "discord";

/// An app one source found. There is no field for a path, launch arguments or a
/// platform id on purpose: they can hold personal data and stay in the adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundApp {
    /// The name its process has, or will have.
    pub process_name: String,
    /// The name the system shows for it, when it has one.
    pub display_name: Option<String>,
    /// The process name made readable, for an app without a better name.
    pub readable_name: String,
    /// Started with arguments, so its name may be that of something the program
    /// opens: a launcher has one entry per game.
    pub is_variant: bool,
    /// Discord shows it by itself.
    pub is_game: bool,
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
        let readable_name = title_case_process_name(process_name);
        let process_name = process_name.trim().to_lowercase();
        // Launch arguments are not known here, so Minecraft (`javaw.exe`) is not
        // recognized.
        let is_game = catalog.is_game(&process_name, exe_path, Vec::new);
        let fork = Program::new(&process_name, exe_path, "", &[]).browser_fork(catalog);
        Self {
            process_name: fork.map_or(process_name, str::to_string),
            display_name,
            readable_name,
            is_variant: false,
            is_game,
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
    /// Discord shows it by itself, so a rule would have no effect.
    pub game: bool,
}

/// Everything found about one app.
#[derive(Default)]
struct Group {
    process_name: String,
    catalog_name: Option<String>,
    readable_name: String,
    /// The names installed entries have, and running processes.
    installed: Vec<FoundApp>,
    running: Vec<FoundApp>,
}

impl Group {
    /// The one name `apps` agree on. Several names mean that none is certain.
    fn agreed_name<'a>(apps: impl Iterator<Item = &'a FoundApp>) -> Option<&'a str> {
        let mut names = apps.filter_map(|app| app.display_name.as_deref());
        let first = names.next()?;
        names.all(|name| name == first).then_some(first)
    }

    /// The catalog's name, else the name the system shows for the program
    /// itself, else the process name.
    fn display_name(&self) -> String {
        let has_main_entry = self.installed.iter().any(|app| !app.is_variant);
        let entries = self
            .installed
            .iter()
            .filter(|app| !(has_main_entry && app.is_variant));
        self.catalog_name
            .as_deref()
            .or_else(|| Self::agreed_name(entries))
            .or_else(|| Self::agreed_name(self.running.iter()))
            .unwrap_or(&self.readable_name)
            .to_string()
    }
}

/// Merges both sources. Apps with the same process name or the same catalog
/// entry are one item, because one rule covers them. The name a running process
/// has is certain, so it wins over an installed entry's. This app is left out,
/// because it is never shown, and so is Discord, where everything is shown.
pub fn merge(
    installed: Vec<FoundApp>,
    running: Vec<FoundApp>,
    catalog: &AppCatalog,
) -> Vec<DiscoveredApp> {
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    let found = running
        .into_iter()
        .map(|app| (app, true))
        .chain(installed.into_iter().map(|app| (app, false)));
    for (found, is_running) in found {
        let name = normalize_process_name(&found.process_name);
        if name.is_empty() || is_own_process(&name) {
            continue;
        }
        let entry = catalog.find_app(&name);
        if entry.is_some_and(|app| app.id == DISCORD_ID) {
            continue;
        }
        let key = entry.map_or(name, |app| format!("catalog:{}", app.id));
        let group = groups.entry(key).or_insert_with(|| Group {
            process_name: found.process_name.clone(),
            catalog_name: entry.map(|app| app.name.clone()),
            readable_name: found.readable_name.clone(),
            ..Default::default()
        });
        if is_running {
            group.running.push(found);
        } else {
            group.installed.push(found);
        }
    }
    let mut apps: Vec<DiscoveredApp> = groups
        .into_values()
        .map(|group| DiscoveredApp {
            display_name: group.display_name(),
            installed: !group.installed.is_empty(),
            running: !group.running.is_empty(),
            game: group
                .installed
                .iter()
                .chain(&group.running)
                .all(|app| app.is_game),
            process_name: group.process_name,
        })
        .collect();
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
    fn a_launcher_is_not_named_after_a_game_it_starts() {
        let entries = || {
            [
                ("Riot Client", ""),
                ("League of Legends", "--launch-product=lol"),
                ("Teamfight Tactics", "--launch-product=tft"),
            ]
            .map(|(name, arguments)| FoundApp {
                is_variant: !arguments.is_empty(),
                ..installed("riotclientservices.exe", name)
            })
            .to_vec()
        };
        let mut reversed = entries();
        reversed.reverse();
        for list in [entries(), reversed] {
            assert_eq!(
                merged(list, vec![]),
                ["riotclientservices.exe | Riot Client | installed"]
            );
        }
        // Without an entry for the launcher itself, no game's name is right.
        assert_eq!(
            merged(
                entries()[1..].to_vec(),
                vec![running("RiotClientServices.exe")]
            ),
            ["riotclientservices.exe | RiotClientServices | both"]
        );
        // One entry with arguments has no other name to be confused with.
        assert_eq!(
            merged(entries()[1..2].to_vec(), vec![]),
            ["riotclientservices.exe | League of Legends | installed"]
        );
    }

    #[test]
    fn a_game_is_marked_whichever_source_knows_its_path() {
        let catalog = crate::infrastructure::catalog::load_catalog();
        let game = |path| FoundApp::new("REPO.exe", path, None, &catalog);
        let path = Some(r"S:\common\REPO\REPO.exe");
        assert!(merge(vec![game(path)], vec![], &catalog)[0].game);
        assert!(merge(vec![], vec![game(path)], &catalog)[0].game);
        // A program that only shares the name can still be added.
        let other = game(Some(r"C:\Tools\repo.exe"));
        assert!(!merge(vec![game(path)], vec![other], &catalog)[0].game);
        let editor = FoundApp::new("code.exe", Some(r"C:\VS Code\Code.exe"), None, &catalog);
        assert!(!merge(vec![], vec![editor], &catalog)[0].game);
    }

    #[test]
    fn a_running_app_keeps_the_case_of_its_name() {
        assert_eq!(
            merged(vec![], vec![running("MyGame-Win64.exe")]),
            ["mygame-win64.exe | MyGame Win64 | running"]
        );
    }

    #[test]
    fn discord_is_not_offered() {
        let catalog = crate::infrastructure::catalog::load_catalog();
        let discord = |name| FoundApp::new(name, None, Some("Discord".to_string()), &catalog);
        for name in ["Discord.exe", "discord"] {
            assert!(merge(vec![discord(name)], vec![discord(name)], &catalog).is_empty());
        }
    }

    #[test]
    fn this_app_does_not_offer_itself() {
        let own = installed("better-rich-presence.exe", "Better Rich Presence");
        assert_eq!(
            merged(vec![own], vec![running("better-rich-presence")]),
            Vec::<String>::new()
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
