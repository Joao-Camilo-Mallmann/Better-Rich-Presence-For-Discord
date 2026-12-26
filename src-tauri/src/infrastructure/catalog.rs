//! The app catalog (`apps.json`) and the list of games shipped with this build.

use crate::domain::catalog::{AppCatalog, AppEntry};

/// The catalog this build ships with.
pub fn load_catalog() -> AppCatalog {
    let apps: Vec<AppEntry> = serde_json::from_str(include_str!("../../../apps.json"))
        .expect("Failed to parse apps.json");
    AppCatalog::from_entries(apps).with_games(include_str!("../../assets/games.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_carry_no_application_id() {
        let registry = load_catalog();
        assert!(!registry.apps().is_empty());
        assert!(registry.apps().iter().all(|app| app.client_id.is_none()));
    }

    #[test]
    fn games_are_known_but_apps_are_not_games() {
        let catalog = load_catalog();
        let is_game = |path: &str| {
            let name = path.rsplit('/').next().unwrap();
            catalog.is_game(name, Some(path), Vec::new)
        };
        for path in [
            "D:/Epic/rocketleague/Binaries/Win64/RocketLeague.exe",
            "S:/steamapps/common/REPO/REPO.exe",
            "S:/steamapps/common/Counter-Strike Global Offensive/game/bin/win64/cs2.exe",
            "S:/steamapps/common/ELDEN RING/Game/eldenring.exe",
            "C:/Riot Games/League of Legends/Game/League of Legends.exe",
        ] {
            assert!(is_game(path), "{path}");
        }
        for path in [
            "C:/Program Files/Krita (x64)/bin/krita.exe",
            "C:/Program Files (x86)/Steam/steam.exe",
            "C:/Riot Games/Riot Client/RiotClientServices.exe",
            "C:/Program Files/Java/bin/javaw.exe",
            "C:/Users/me/AppData/Local/Programs/Microsoft VS Code/Code.exe",
            "/usr/bin/dolphin",
            // On Discord's list, but people keep them open while they do other things.
            "C:/Program Files/JASP/JASP.exe",
            "C:/Users/me/AppData/Local/exodus/Exodus.exe",
            "C:/Program Files/Aseprite/Aseprite.exe",
            "S:/steamapps/common/GameMaker Studio 2/GameMaker.exe",
            "S:/steamapps/common/RPG Maker MZ/RPGMZ.exe",
            "S:/steamapps/common/Substance 3D Painter 2022/Adobe Substance 3D Painter.exe",
            "S:/steamapps/common/VEGAS Pro 14.0/vegas140_x64.exe",
            "S:/steamapps/common/MyDockFinder/dock_64.exe",
            "S:/steamapps/common/Lossless Scaling/LosslessScaling.exe",
        ] {
            assert!(!is_game(path), "{path}");
        }
    }

    #[test]
    fn entry_may_set_its_own_application_id() {
        let entry: AppEntry = serde_json::from_str(
            r#"{"id":"x","name":"X","executables":["x"],"client_id":"42","category":"editor"}"#,
        )
        .unwrap();
        assert_eq!(entry.client_id.as_deref(), Some("42"));
    }

    #[test]
    fn find_by_id_or_executable_matches_app_icon_lookup() {
        let registry = load_catalog();
        assert_eq!(
            registry
                .find_by_id_or_executable("firefox")
                .map(|a| a.id.as_str()),
            Some("firefox")
        );
        assert_eq!(
            registry
                .find_by_id_or_executable("vscode")
                .map(|a| a.id.as_str()),
            Some("vscode")
        );
        assert_eq!(
            registry
                .find_by_id_or_executable("code.exe")
                .map(|a| a.id.as_str()),
            Some("vscode")
        );
        assert!(registry.find_by_id_or_executable("rust-logo").is_none());
    }

    #[test]
    fn find_app_matches_expanded_browsers_and_filmora() {
        let registry = load_catalog();
        for (exe, expected_id) in [
            ("helium.exe", "helium"),
            ("chromium", "chromium"),
            ("librewolf.exe", "librewolf"),
            ("operagx.exe", "operagx"),
            ("torbrowser.exe", "torbrowser"),
            ("safari", "safari"),
            ("zen-browser", "zen"),
            ("brave-browser", "brave"),
            ("wondershare filmora.exe", "wondersharefilmora"),
            ("filmora14.exe", "wondersharefilmora"),
        ] {
            let app = registry
                .find_app(exe)
                .unwrap_or_else(|| panic!("missing catalog entry for {exe}"));
            assert_eq!(app.id, expected_id, "unexpected id for {exe}");
            assert!(app.icon_url.is_some(), "missing icon_url for {expected_id}");
        }
    }
}
