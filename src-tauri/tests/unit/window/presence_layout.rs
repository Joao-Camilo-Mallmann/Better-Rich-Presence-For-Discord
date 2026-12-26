//! Presence layout, default and idle presences, labels and timestamps.

use super::support::*;
use crate::domain::window_presence::*;

#[test]
fn test_same_visible_content_ignores_only_the_timestamp() {
    let a = PresenceData {
        timestamp: 1,
        ..PresenceData::default_at(0)
    };
    let b = PresenceData {
        timestamp: 2,
        ..a.clone()
    };
    assert!(same_visible_content(&a, &b));

    let c = PresenceData {
        large_text: "Other".to_string(),
        ..a.clone()
    };
    assert!(!same_visible_content(&a, &c));
}

#[test]
fn test_catalog_app_layout() {
    let registry = load_catalog();
    let data = prepared(fallback_presence(
        &registry,
        "firefox",
        "GitHub - Mozilla Firefox",
        None,
        None,
        Some("Firefox".to_string()),
    ));
    assert_eq!(data.activity_name, "Better Rich Presence");
    assert_eq!(data.details, "Firefox");
    assert_eq!(data.state, "Browsing GitHub");
    assert_eq!(data.large_text, "Firefox");
    assert!(
        data.large_image.starts_with("https://cdn.jsdelivr.net/")
            && data.large_image.ends_with("/firefox.png"),
        "{}",
        data.large_image
    );
}

#[test]
fn test_unknown_app_layout() {
    let registry = load_catalog();
    let data = prepared(fallback_presence(
        &registry,
        "my-tool.exe",
        "Report Q3",
        None,
        None,
        None,
    ));
    assert_eq!(data.details, "my-tool");
    assert_eq!(data.state, "Active");
    assert_eq!(data.large_image, crate::domain::presence::LOGO_IMAGE_URL);

    let untitled = fallback_presence(&registry, "my-tool", "", None, None, None);
    assert_eq!(untitled.state, "Active");
}

#[test]
fn test_display_process_name() {
    assert_eq!(display_process_name("my-tool"), "my-tool");
    assert_eq!(display_process_name(" My-Tool.EXE "), "My-Tool");
    assert_eq!(display_process_name(""), "Unknown app");
}

#[test]
fn test_idle_presence_is_english() {
    let idle = idle_presence("Away", 0);
    assert_eq!(idle.details, "Away");
    assert_eq!(idle.state, "Idle");
    assert_eq!(idle.large_text, "Idle");
}

#[test]
fn test_default_presence_is_english_with_logo() {
    let data = PresenceData::default_at(0);
    assert_eq!(data.details, "Browsing the PC");
    assert_eq!(data.state, "Just chilling...");
    assert_eq!(data.large_image, crate::domain::presence::LOGO_IMAGE_URL);
    assert_eq!(
        data.activity_name,
        crate::domain::presence::DEFAULT_ACTIVITY_NAME
    );
}

#[test]
fn test_presence_app_label_and_summary() {
    let ide = PresenceData {
        details: "Visual Studio Code · demo".to_string(),
        state: "Editing main.rs (Rust)".to_string(),
        large_text: "Visual Studio Code".to_string(),
        ..PresenceData::default_at(0)
    };
    assert_eq!(presence_app_label(&ide), "Visual Studio Code");
    assert_eq!(
        format_presence_summary(&ide),
        "\"Visual Studio Code · demo\" · \"Editing main.rs (Rust)\""
    );

    let claude = PresenceData {
        details: "Claude Code · Better-RPC".to_string(),
        state: "Thinking".to_string(),
        large_text: "Claude Opus 4.6".to_string(),
        ..PresenceData::default_at(0)
    };
    assert_eq!(presence_app_label(&claude), "Claude Code");

    let idle = idle_presence("BRB", 0);
    assert_eq!(presence_app_label(&idle), "Idle");
    assert_eq!(format_presence_summary(&idle), "\"BRB\" · \"Idle\"");

    let details_only = PresenceData {
        details: "Notes".to_string(),
        state: String::new(),
        large_text: String::new(),
        ..PresenceData::default_at(0)
    };
    assert_eq!(presence_app_label(&details_only), "Notes");
    assert_eq!(format_presence_summary(&details_only), "\"Notes\"");

    let empty = PresenceData {
        details: String::new(),
        state: String::new(),
        large_text: String::new(),
        ..PresenceData::default_at(0)
    };
    assert_eq!(presence_app_label(&empty), "Unknown");
    assert_eq!(format_presence_summary(&empty), "No details");
}
