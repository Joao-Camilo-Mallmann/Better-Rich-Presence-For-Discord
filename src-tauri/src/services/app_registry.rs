use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub executables: Vec<String>,
    /// Discord application registered for this app. `None` uses the shared
    /// build-time Application ID.
    #[serde(default)]
    pub client_id: Option<String>,
    pub category: String,
    pub icon_url: Option<String>,
}

pub struct AppRegistry {
    apps: Vec<AppEntry>,
}

impl AppRegistry {
    pub fn new() -> Self {
        let json_data = include_str!("../../../apps.json");
        let apps: Vec<AppEntry> =
            serde_json::from_str(json_data).expect("Failed to parse apps.json");
        Self { apps }
    }

    pub fn find_app(&self, process_name: &str) -> Option<&AppEntry> {
        let proc = process_name
            .strip_suffix(".exe")
            .unwrap_or(process_name)
            .to_lowercase();

        self.apps.iter().find(|app| {
            app.executables.iter().any(|exe| {
                let e = exe.strip_suffix(".exe").unwrap_or(exe).to_lowercase();
                e == proc
            })
        })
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

/// The text before the last ` - ` in a window title (apps usually append their
/// own name there), trimmed. The whole title when there is no separator.
fn title_subject(title: &str) -> &str {
    match title.rfind(" - ") {
        Some(idx) => title[..idx].trim(),
        None => title.trim(),
    }
}

/// Describes what the user is doing in an app, from its catalog category and
/// window title. This is the presence's `state` line; `details` is the app name.
///
/// `window_title` must be the title that may be published (see
/// `domain::title_privacy::publishable_title`); an empty title gives the
/// category's generic activity. `app_id` is the catalog id, used to tell
/// whether a browser window may be private.
pub fn format_app_presence(
    category: &str,
    app_id: &str,
    app_name: &str,
    window_title: &str,
) -> String {
    let title = window_title.trim();
    let subject = title_subject(title);
    let has_subject = !subject.is_empty() && !subject.eq_ignore_ascii_case(app_name);

    match category {
        "editor" => {
            let file_name = match title.split(" - ").next() {
                Some(first) if title.contains(" - ") => first
                    .trim()
                    .trim_start_matches('●')
                    .trim_start_matches('*')
                    .trim(),
                _ => title,
            };
            if file_name.is_empty() || file_name.eq_ignore_ascii_case(app_name) {
                "No file open".to_string()
            } else {
                format!("Editing {}", file_name)
            }
        }
        "browser" => {
            match crate::domain::browser::extract_browser_subject(app_id, app_name, title) {
                Some(page) => format!("Browsing {}", page),
                None => "Browsing the web".to_string(),
            }
        }
        "communication" => "Chatting / In a call".to_string(),
        "terminal" => "Using the terminal".to_string(),
        "remote" => "Working on a remote machine".to_string(),
        "mail" => "Checking email".to_string(),
        "productivity" if has_subject => format!("Working on {}", subject),
        "productivity" => "Working".to_string(),
        "design" if has_subject => format!("Designing {}", subject),
        "design" => "Designing".to_string(),
        "developer" if has_subject => format!("Developing {}", subject),
        "developer" => "Developing".to_string(),
        "media" if has_subject => format!("Watching / Listening to {}", subject),
        "media" => "Playing media".to_string(),
        "gaming" => "Playing".to_string(),
        "security" | "database" => "Active".to_string(),
        "data" => "Analyzing data".to_string(),
        _ => "Active".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_carry_no_application_id() {
        let registry = AppRegistry::new();
        assert!(!registry.apps.is_empty());
        assert!(registry.apps.iter().all(|app| app.client_id.is_none()));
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
    fn browser_names_the_page() {
        assert_eq!(
            format_app_presence("browser", "firefox", "Firefox", "GitHub - Mozilla Firefox"),
            "Browsing GitHub"
        );
        assert_eq!(
            format_app_presence("browser", "zen", "Zen Browser", "Docs — Zen Browser"),
            "Browsing Docs"
        );
        assert_eq!(
            format_app_presence(
                "browser",
                "edge",
                "Microsoft Edge",
                "Sample Page - Profile 1 - Microsoft\u{200b} Edge"
            ),
            "Browsing Sample Page"
        );
        assert_eq!(
            format_app_presence("browser", "helium", "Helium Browser", "New Tab - Helium"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "firefox", "Firefox", "Firefox"),
            "Browsing the web"
        );
        assert_eq!(
            format_app_presence("browser", "firefox", "Firefox", ""),
            "Browsing the web"
        );
    }

    #[test]
    fn browser_never_names_the_page_of_a_window_that_may_be_private() {
        for (id, name, title) in [
            (
                "firefox",
                "Firefox",
                "Medical Portal — Mozilla Firefox Private Browsing",
            ),
            (
                "firefox",
                "Firefox",
                "Portal — Mozilla Firefox — navegação privativa",
            ),
            (
                "edge",
                "Microsoft Edge",
                "Mail - [InPrivate] - Microsoft\u{200b} Edge",
            ),
            ("torbrowser", "Tor Browser", "DuckDuckGo — Tor Browser"),
            // Incognito and normal windows have the same title in these.
            ("chrome", "Google Chrome", "Sample Page - Google Chrome"),
            ("helium", "Helium Browser", "Sample Page - Helium"),
            (
                "brave",
                "Brave Browser",
                "Lab results - Patient Portal - Brave",
            ),
        ] {
            assert_eq!(
                format_app_presence("browser", id, name, title),
                "Browsing the web",
                "{id}: {title}"
            );
        }
    }

    #[test]
    fn terminal_remote_and_mail_apps_have_their_own_generic_activity() {
        assert_eq!(
            format_app_presence(
                "terminal",
                "terminal",
                "Windows Terminal",
                "user@devbox: ~/projects/demo"
            ),
            "Using the terminal"
        );
        assert_eq!(
            format_app_presence(
                "remote",
                "filezilla",
                "FileZilla",
                "sftp://deploy@203.0.113.7 - FileZilla"
            ),
            "Working on a remote machine"
        );
        assert_eq!(
            format_app_presence(
                "mail",
                "outlook",
                "Microsoft Outlook",
                "Inbox - user@example.com - Outlook"
            ),
            "Checking email"
        );
    }

    #[test]
    fn productivity_without_useful_title_is_generic() {
        assert_eq!(
            format_app_presence("productivity", "notion", "Notion", "Notion"),
            "Working"
        );
        assert_eq!(
            format_app_presence("productivity", "notion", "Notion", "Roadmap - Notion"),
            "Working on Roadmap"
        );
    }

    #[test]
    fn editor_names_the_file() {
        assert_eq!(
            format_app_presence("editor", "zed", "Zed", "● main.rs - project - Zed"),
            "Editing main.rs"
        );
        assert_eq!(
            format_app_presence("editor", "zed", "Zed", "notes.md"),
            "Editing notes.md"
        );
        assert_eq!(
            format_app_presence("editor", "zed", "Zed", "Zed"),
            "No file open"
        );
        assert_eq!(
            format_app_presence("editor", "zed", "Zed", ""),
            "No file open"
        );
    }

    #[test]
    fn media_names_the_track() {
        assert_eq!(
            format_app_presence("media", "vlc", "VLC", "song.mp3 - VLC media player"),
            "Watching / Listening to song.mp3"
        );
        assert_eq!(
            format_app_presence("media", "vlc", "VLC", "VLC"),
            "Playing media"
        );
    }

    #[test]
    fn generic_and_sensitive_categories_never_leak_window_titles() {
        assert_eq!(
            format_app_presence("generic", "", "my-tool", "Report Q3"),
            "Active"
        );
        assert_eq!(format_app_presence("generic", "", "my-tool", ""), "Active");
        assert_eq!(
            format_app_presence(
                "database",
                "dbeaver",
                "DBeaver",
                "prod_db - postgres@10.0.0.5 - DBeaver"
            ),
            "Active"
        );
        assert_eq!(
            format_app_presence(
                "security",
                "1password",
                "1Password",
                "Personal Vault — 1Password"
            ),
            "Active"
        );
        assert_eq!(
            format_app_presence(
                "data",
                "powerbi",
                "Power BI",
                "Q4 Revenue - Power BI Desktop"
            ),
            "Analyzing data"
        );
    }

    #[test]
    fn find_by_id_or_executable_matches_app_icon_lookup() {
        let registry = AppRegistry::new();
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
        let registry = AppRegistry::new();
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
