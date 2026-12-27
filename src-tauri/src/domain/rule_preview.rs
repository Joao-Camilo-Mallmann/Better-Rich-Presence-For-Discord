//! What a rule looks like on Discord while the user edits it. The text is made by
//! the rules that make the real one, from an invented window title: a real title
//! is personal data and the app may not even be open.

use serde::Serialize;

use crate::domain::catalog::{AppCatalog, AppEntry};
use crate::domain::presence::PresenceData;
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::window_presence::{
    prepare_for_discord, resolve_window_effective_name, title_context, window_view, WindowSnapshot,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RulePreview {
    pub presence: PresenceData,
    /// What the user can add to their own text for this app: `{file}`, `{title}`,
    /// or nothing when it would always be left out.
    pub placeholder: Option<&'static str>,
    /// Whether automatic text names what is open. `None` for an app that never may,
    /// and for an editor, which always does.
    pub shares_title: Option<bool>,
    /// Whether Discord shows this game by itself, so the rule is not used.
    pub left_to_discord: bool,
    /// Whether a game uses this file name too. Which program it is shows only
    /// while it runs.
    pub may_be_a_game: bool,
}

/// `None` when the rule matches no program. `is_shared_client` tells whether the
/// application this build ships with is used, given the one the rule names.
pub fn preview_rule(
    mut rule: AppRule,
    catalog: &AppCatalog,
    settings: &Settings,
    is_shared_client: impl FnOnce(Option<u64>) -> bool,
) -> Option<RulePreview> {
    // A switched-off app shows nothing, but its text can still be edited.
    rule.enabled = true;
    let app = catalog.find_app(&rule.process_name);
    let window = WindowSnapshot {
        process_name: rule.process_name.clone(),
        window_title: example_title(app),
        ..WindowSnapshot::default()
    };
    let rules = [rule];
    let view = window_view(&window, &rules, catalog, settings.share_window_titles)?;
    let shared_client = is_shared_client(view.own_client_id());
    let mut presence = view.presence(catalog, None, None, shared_client, 0);
    prepare_for_discord(catalog, shared_client, None, &mut presence);

    let title = &window.window_title;
    let process = resolve_window_effective_name(&window, &rules, catalog);
    let titles = title_context(&window.process_name, &process, app, title, true);
    let is_editor = app.is_some_and(|app| app.category == "editor");
    let placeholder = if is_editor {
        Some("{file}")
    } else {
        (!titles.placeholder(title).is_empty()).then_some("{title}")
    };
    let may_share_title = !is_editor && !titles.generated(title).is_empty();
    let shares_title = may_share_title.then(|| {
        rules[0]
            .share_window_title
            .unwrap_or(settings.share_window_titles)
    });
    let is_game = settings
        .let_discord_show_games
        .then(|| catalog.is_game_by_name(&window.process_name))
        .flatten();
    Some(RulePreview {
        presence,
        placeholder,
        shares_title,
        left_to_discord: is_game == Some(true),
        may_be_a_game: is_game == Some(false),
    })
}

/// A window title in the form this kind of app uses.
fn example_title(app: Option<&AppEntry>) -> String {
    let Some(app) = app else {
        return "Window title".to_string();
    };
    match app.category.as_str() {
        "editor" => format!("main.py - my-project - {}", app.name),
        // The browser's name at the end marks a window that is not private. Edge
        // puts the profile's name before it.
        "browser" if app.id == "edge" => format!("Page title - Profile - {}", app.name),
        "browser" => format!("Page title - {}", app.name),
        "productivity" => "Document name".to_string(),
        "design" => "File name".to_string(),
        "developer" => "Project name".to_string(),
        "media" if app.id == "spotify" => "Artist - Song".to_string(),
        "media" => "Song or video".to_string(),
        _ => "Window title".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::catalog::load_catalog;

    fn preview(process: &str, name: &str, details: &str, state: &str) -> RulePreview {
        changed(process, name, details, state, |_| {})
    }

    fn changed(
        process: &str,
        name: &str,
        details: &str,
        state: &str,
        change: impl FnOnce(&mut AppRule),
    ) -> RulePreview {
        let mut rule = AppRule::new(process, name, details, state, "auto");
        change(&mut rule);
        preview_rule(rule, &load_catalog(), &Settings::default(), |own_id| {
            own_id.is_none()
        })
        .unwrap()
    }

    fn lines(preview: &RulePreview) -> (&str, &str) {
        (&preview.presence.details, &preview.presence.state)
    }

    #[test]
    fn automatic_text_says_what_the_app_is_for() {
        let vlc = preview("vlc.exe", "VLC", "", "");
        assert_eq!(lines(&vlc), ("VLC", "Playing media"));
        assert_eq!(vlc.presence.activity_name, "Better Rich Presence");
        assert!(vlc.presence.large_image.ends_with("/vlcmediaplayer.png"));
        let unknown = preview("my-tool.exe", "My Tool", "", "");
        assert_eq!(lines(&unknown), ("My Tool", "Active"));
    }

    #[test]
    fn own_text_looks_as_it_will_on_discord() {
        assert_eq!(
            lines(&preview("vlc.exe", "VLC", "Film night", "With friends")),
            ("VLC - Film night", "With friends")
        );
        assert_eq!(
            lines(&preview("my-tool.exe", "My Tool", "", "In {title}")),
            ("My Tool", "In Window title")
        );
    }

    #[test]
    fn a_switched_off_app_can_still_be_previewed() {
        let hidden = changed("vlc.exe", "VLC", "", "", |rule| rule.enabled = false);
        assert_eq!(lines(&hidden), ("VLC", "Playing media"));
    }

    #[test]
    fn sharing_what_is_open_shows_an_example() {
        let shared = |process: &str, name: &str| {
            let preview = changed(process, name, "", "", |rule| {
                rule.share_window_title = Some(true);
            });
            assert_eq!(preview.shares_title, Some(true), "{process}");
            assert_eq!(preview.placeholder, Some("{title}"), "{process}");
            preview.presence.state
        };
        for browser in ["firefox.exe", "librewolf.exe", "zen.exe", "msedge.exe"] {
            assert_eq!(shared(browser, "B"), "Browsing Page title", "{browser}");
        }
        assert_eq!(shared("vlc.exe", "VLC"), "Playing Song or video");
        assert_eq!(shared("notion.exe", "Notion"), "Working on Document name");
        assert_eq!(shared("figma.exe", "Figma"), "Designing File name");
        assert_eq!(shared("postman.exe", "Postman"), "Developing Project name");
    }

    #[test]
    fn spotify_shows_an_artist_and_a_song() {
        let spotify = changed("spotify.exe", "Spotify", "", "", |rule| {
            rule.share_window_title = Some(true);
        });
        assert_eq!(lines(&spotify), ("Spotify", "Playing Artist - Song"));
    }

    #[test]
    fn a_game_discord_shows_by_itself_is_told_apart() {
        for (process, leave_games, expected) in [
            ("rocketleague.exe", true, (true, false)),
            ("rocketleague.exe", false, (false, false)),
            ("vlc.exe", true, (false, false)),
            // Only one game's folder or argument makes these a game.
            ("java.exe", true, (false, true)),
            ("javaw.exe", true, (false, true)),
            ("java.exe", false, (false, false)),
        ] {
            let rule = AppRule::new(process, "App", "", "", "auto");
            let settings = Settings {
                let_discord_show_games: leave_games,
                ..Settings::default()
            };
            let preview = preview_rule(rule, &load_catalog(), &settings, |_| true).unwrap();
            let told = (preview.left_to_discord, preview.may_be_a_game);
            assert_eq!(told, expected, "{process} {leave_games}");
        }
    }

    #[test]
    fn the_apps_own_choice_about_titles_wins_over_settings() {
        for (own, setting, expected) in [
            (None, false, false),
            (None, true, true),
            (Some(false), true, false),
            (Some(true), false, true),
        ] {
            let mut rule = AppRule::new("vlc.exe", "VLC", "", "", "auto");
            rule.share_window_title = own;
            let settings = Settings {
                share_window_titles: setting,
                ..Settings::default()
            };
            let preview = preview_rule(rule, &load_catalog(), &settings, |_| true).unwrap();
            assert_eq!(preview.shares_title, Some(expected), "{own:?} {setting}");
            assert_eq!(
                preview.presence.state != "Playing media",
                expected,
                "{own:?} {setting}"
            );
        }
    }

    #[test]
    fn an_app_whose_title_is_never_shown_offers_nothing_to_add() {
        for (process, state) in [
            ("windowsterminal.exe", "Using the terminal"),
            ("chrome.exe", "Browsing the web"),
            ("outlook.exe", "Checking email"),
        ] {
            let locked = changed(process, "App", "", "", |rule| {
                rule.share_window_title = Some(true);
            });
            assert_eq!(lines(&locked), ("App", state), "{process}");
            assert_eq!(locked.placeholder, None, "{process}");
            assert_eq!(locked.shares_title, None, "{process}");
        }
    }

    #[test]
    fn a_title_can_be_added_to_own_text_of_an_unknown_app_only() {
        let unknown = preview("my-tool.exe", "My Tool", "", "");
        assert_eq!(unknown.placeholder, Some("{title}"));
        assert_eq!(unknown.shares_title, None);
    }

    #[test]
    fn every_editor_shows_an_example_file() {
        let catalog = load_catalog();
        let editors: Vec<_> = catalog
            .apps()
            .iter()
            .filter(|app| app.category == "editor" && !app.executables.is_empty())
            .collect();
        assert!(editors.len() > 10);
        for app in editors {
            let editor = preview(&app.executables[0], &app.name, "", "");
            assert_eq!(
                lines(&editor),
                (
                    format!("{} · my-project", app.name).as_str(),
                    "Editing main.py (Python)"
                ),
                "{}",
                app.id
            );
            assert_eq!(editor.placeholder, Some("{file}"), "{}", app.id);
            assert_eq!(editor.shares_title, None, "{}", app.id);
            let own = preview(&app.executables[0], &app.name, "", "In {file}");
            assert_eq!(own.presence.state, "In main.py", "{}", app.id);
        }
    }

    #[test]
    fn an_app_with_its_own_application_has_its_own_title() {
        let own = changed("vlc.exe", "VLC", "Film night", "", |rule| {
            rule.client_id = Some("1".repeat(18));
        });
        assert_eq!(own.presence.activity_name, "VLC");
        assert_eq!(lines(&own), ("Film night", ""));
    }
}
