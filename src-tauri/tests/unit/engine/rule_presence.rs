//! Presences built from a user rule.

use super::support::*;
use crate::services::engine::*;

#[test]
fn test_rule_presence_keeps_user_text() {
    let registry = AppRegistry::new();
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
fn test_rule_image_catalog_id_resolves_to_icon() {
    let registry = AppRegistry::new();
    let rule = AppRule::new("notes-app", "Notes", "x", "y", "firefox");
    let data = prepared(rule_presence(&registry, &rule, "notes-app", "", None, true));
    assert!(
        data.large_image.ends_with("/firefox.png"),
        "{}",
        data.large_image
    );
}
