//! The app catalog shipped with this build (`apps.json`).

use crate::domain::catalog::{AppCatalog, AppEntry};

/// The catalog this build ships with.
pub fn load_catalog() -> AppCatalog {
    let apps: Vec<AppEntry> = serde_json::from_str(include_str!("../../../apps.json"))
        .expect("Failed to parse apps.json");
    AppCatalog::from_entries(apps)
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
