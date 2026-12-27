//! What the system tray shows: its tooltip and the grey rows of its menu.

use crate::domain::presence::{PresenceData, DEFAULT_ACTIVITY_NAME};
use crate::domain::text::{truncate_discord_text, truncate_for_log, MAX_DISCORD_TEXT_BYTES};

/// A longer row would make the menu as wide as the longest file name.
const MAX_ROW_CHARS: usize = 48;

/// Snapshot of what the system tray displays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraySnapshot {
    pub tooltip: String,
    /// The state, then what friends see.
    pub rows: Vec<String>,
    pub sharing_checked: bool,
}

/// `presence` is what Discord was given; it shows here only while Discord can show it.
pub fn format_tray_snapshot(
    sharing_enabled: bool,
    connected: bool,
    presence_state: &str,
    presence: Option<&PresenceData>,
) -> TraySnapshot {
    let is_live = connected || matches!(presence_state, "Connected" | "Updating");
    let state = match presence_state {
        _ if !sharing_enabled => "Sharing off",
        "PausedByGame" => "Paused for a game",
        _ if is_live => "Live on Discord",
        "WaitingDiscord" => "Connecting to Discord",
        _ => "Not connected to Discord",
    };
    let shown = presence.filter(|_| state == "Live on Discord");
    let app = shown
        .map(|shown| shown.large_text.trim())
        .filter(|app| !app.is_empty() && *app != "Better Rich Presence");

    TraySnapshot {
        tooltip: match app {
            Some(app) => format!("Better Rich Presence — Showing {app}"),
            None => format!("Better Rich Presence — {state}"),
        },
        rows: std::iter::once(state.to_string())
            .chain(shown.map(presence_rows).unwrap_or_default())
            .collect(),
        sharing_checked: sharing_enabled,
    }
}

/// The lines of the activity, as on Discord. The shared application's name says
/// nothing about the app, so it is left out.
fn presence_rows(shown: &PresenceData) -> Vec<String> {
    let name = Some(&shown.activity_name).filter(|name| *name != DEFAULT_ACTIVITY_NAME);
    let mut rows: Vec<String> = name
        .into_iter()
        .chain([&shown.details, &shown.state])
        .map(|line| truncate_discord_text(line, MAX_DISCORD_TEXT_BYTES))
        .map(|line| truncate_for_log(&line, MAX_ROW_CHARS))
        .filter(|line| !line.is_empty())
        .collect();
    rows.dedup();
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editing() -> PresenceData {
        PresenceData {
            details: "Visual Studio Code · my-project".to_string(),
            state: "Editing App.tsx (TypeScript)".to_string(),
            large_text: "Visual Studio Code".to_string(),
            ..PresenceData::default_at(7)
        }
    }

    #[test]
    fn the_menu_shows_what_friends_see() {
        let live = format_tray_snapshot(true, true, "Connected", Some(&editing()));
        assert_eq!(
            live.rows,
            [
                "Live on Discord",
                "Visual Studio Code · my-project",
                "Editing App.tsx (TypeScript)"
            ]
        );
        assert_eq!(
            live.tooltip,
            "Better Rich Presence — Showing Visual Studio Code"
        );
        assert!(live.sharing_checked);
    }

    #[test]
    fn nothing_is_previewed_while_friends_see_nothing() {
        for (sharing, connected, state, expected) in [
            (false, true, "Connected", "Sharing off"),
            (true, true, "PausedByGame", "Paused for a game"),
            (true, false, "WaitingDiscord", "Connecting to Discord"),
            (true, false, "Disconnected", "Not connected to Discord"),
        ] {
            let snapshot = format_tray_snapshot(sharing, connected, state, Some(&editing()));
            assert_eq!(snapshot.rows, [expected]);
            assert_eq!(
                snapshot.tooltip,
                format!("Better Rich Presence — {expected}")
            );
            assert_eq!(snapshot.sharing_checked, sharing);
        }
    }

    #[test]
    fn a_line_is_cut_where_discord_cuts_it() {
        let shown = PresenceData {
            details: "\u{1f3b5}".repeat(48),
            ..editing()
        };
        let rows = format_tray_snapshot(true, true, "Connected", Some(&shown)).rows;
        assert_eq!(rows[1], "\u{1f3b5}".repeat(31) + "...");
    }

    #[test]
    fn no_app_means_only_the_state() {
        let snapshot = format_tray_snapshot(true, true, "Connected", None);
        assert_eq!(snapshot.rows, ["Live on Discord"]);
        assert_eq!(snapshot.tooltip, "Better Rich Presence — Live on Discord");
    }

    #[test]
    fn an_own_application_shows_its_name_once() {
        let mut shown = PresenceData {
            activity_name: "Notion".to_string(),
            details: "Notion".to_string(),
            state: "  Planning\nthe trip ".to_string(),
            ..editing()
        };
        let rows =
            |shown: &PresenceData| format_tray_snapshot(true, true, "Connected", Some(shown)).rows;
        assert_eq!(
            rows(&shown),
            ["Live on Discord", "Notion", "Planning the trip"]
        );
        shown.state = "x".repeat(200);
        assert_eq!(rows(&shown)[2].chars().count(), MAX_ROW_CHARS);
    }
}
