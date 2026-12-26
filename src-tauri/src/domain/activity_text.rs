//! What the user is doing, in words: the generated `state` line per category.

use crate::domain::browser::extract_browser_subject;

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
    // Spotify's title is `Artist - Song`, or its own name and plan while nothing plays.
    let is_spotify = app_id == "spotify";
    let subject = if is_spotify {
        title
    } else {
        title_subject(title)
    };
    let has_subject = !subject.is_empty()
        && !subject.eq_ignore_ascii_case(app_name)
        && !(is_spotify && subject.starts_with("Spotify"));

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
        "browser" => match extract_browser_subject(app_id, app_name, title) {
            Some(page) => format!("Browsing {}", page),
            None => "Browsing the web".to_string(),
        },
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
        "media" if has_subject => format!("Playing {}", subject),
        "media" => "Playing media".to_string(),
        // Stores and launchers: Discord shows the games themselves.
        "gaming" => "Browsing games".to_string(),
        "security" | "database" => "Active".to_string(),
        "data" => "Analyzing data".to_string(),
        _ => "Active".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_store_is_not_a_game_being_played() {
        assert_eq!(
            format_app_presence("gaming", "steam", "Steam", "Steam"),
            "Browsing games"
        );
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
            "Playing song.mp3"
        );
        assert_eq!(
            format_app_presence("media", "vlc", "VLC", "VLC"),
            "Playing media"
        );
    }

    #[test]
    fn spotify_names_the_artist_and_the_song() {
        let spotify = |title| format_app_presence("media", "spotify", "Spotify", title);
        assert_eq!(spotify("Artist - Song"), "Playing Artist - Song");
        assert_eq!(
            spotify("Artist - Song - Live at the Hall"),
            "Playing Artist - Song - Live at the Hall"
        );
        // Its titles while nothing plays.
        for idle in ["Spotify", "Spotify Free", "Spotify Premium", ""] {
            assert_eq!(spotify(idle), "Playing media", "{idle}");
        }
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
}
