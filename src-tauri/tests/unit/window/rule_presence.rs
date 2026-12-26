//! Presences built from a user rule.

use super::support::*;
use crate::domain::window_presence::*;

#[test]
fn test_rule_presence_keeps_user_text() {
    let registry = load_catalog();
    let mut notes = AppRule::new(
        "notes-app",
        "Notes",
        "Writing {title}",
        "Focus mode",
        "auto",
    );
    notes.enabled = true;
    let data = prepared(rule_presence(
        &registry,
        &notes,
        "notes-app",
        "Plan",
        None,
        true,
    ));
    assert_eq!(data.details, "Notes - Writing Plan");
    assert_eq!(data.state, "Focus mode");
    assert_eq!(data.large_text, "Notes");
    assert_eq!(data.large_image, crate::domain::presence::LOGO_IMAGE_URL);

    notes.details = String::new();
    let data = rule_presence(&registry, &notes, "notes-app", "Plan", None, true);
    assert_eq!(data.details, "Notes");
    assert_eq!(data.small_image, "");
    assert_eq!(data.small_text, "");
}

#[test]
fn a_rule_without_text_of_its_own_says_what_the_app_is_for() {
    let registry = load_catalog();
    let shown = |process: &str, name: &str, details: &str, state: &str| {
        let rule = AppRule::new(process, name, details, state, "auto");
        let title = "holiday.mp4 - VLC media player";
        let data = rule_presence(&registry, &rule, process, title, None, true);
        (data.details, data.state)
    };
    let text = |details: &str, state: &str| (details.to_string(), state.to_string());
    // As the picker saves it, and as earlier versions did.
    assert_eq!(
        shown("vlc.exe", "VLC", "", ""),
        text("VLC", "Playing media")
    );
    assert_eq!(
        shown("vlc.exe", "VLC", "VLC", "Working"),
        text("VLC", "Playing media")
    );
    assert_eq!(
        shown("vlc.exe", "Movies", "", ""),
        text("Movies", "Playing media")
    );
    assert_eq!(
        shown("my-tool.exe", "My Tool", "", ""),
        text("My Tool", "Active")
    );
    // Text of the user's own stays, also when the second line is left empty.
    assert_eq!(
        shown("vlc.exe", "VLC", "Film night", ""),
        text("VLC - Film night", "")
    );
    assert_eq!(
        shown("vlc.exe", "VLC", "", "With friends"),
        text("VLC", "With friends")
    );
}

#[test]
fn test_rule_image_catalog_id_resolves_to_icon() {
    let registry = load_catalog();
    let rule = AppRule::new("notes-app", "Notes", "x", "y", "firefox");
    let data = prepared(rule_presence(&registry, &rule, "notes-app", "", None, true));
    assert!(
        data.large_image.ends_with("/firefox.png"),
        "{}",
        data.large_image
    );
}
