//! Cleaning the window snapshot before it is resolved.

use super::support::*;
use crate::domain::window_presence::*;

#[test]
fn test_snapshot_drops_a_title_that_repeats_the_process_name() {
    assert_eq!(detected("code", None, "code").window_title, "");
    assert_eq!(detected("Code.exe", None, "code.exe").window_title, "");
    assert_eq!(
        detected("code", None, "main.rs - code - Visual Studio Code").window_title,
        "main.rs - code - Visual Studio Code"
    );
    // The raw detected name decides, even when it resolves to another app.
    let fork = detected(
        "chrome.exe",
        Some(r"C:\Program Files\Helium\chrome.exe"),
        "chrome.exe",
    );
    assert_eq!(fork.window_title, "");
}

#[test]
fn test_process_name_title_is_not_parsed_as_window_content() {
    let registry = load_catalog();

    // Editor reported by the process-scan fallback: no workspace, file or badge.
    let data = window_presence("code", "code");
    assert_eq!(data.details, "Visual Studio Code");
    assert_eq!(data.state, "Active");
    assert_eq!(data.small_image, "");
    assert_eq!(data.small_text, "");

    // App outside the catalog: the process name is not its activity.
    let snapshot = detected("my-tool", None, "my-tool");
    let data = fallback_presence(
        &registry,
        &snapshot.process_name,
        &snapshot.window_title,
        None,
        None,
        None,
    );
    assert_eq!(data.state, "Active");

    // Rule template: `{title}` renders empty.
    let mut notes = AppRule::new("notes", "Notes", "Writing {title}", "Focus mode", "auto");
    notes.enabled = true;
    let snapshot = detected("notes", None, "notes");
    let data = rule_presence(
        &registry,
        &notes,
        &snapshot.process_name,
        &snapshot.window_title,
        None,
        true,
    );
    assert_eq!(data.details, "Notes - Writing");

    // A real title still yields the file, workspace and language badge.
    let data = window_presence("code", "main.rs - code - Visual Studio Code");
    assert_eq!(data.details, "Visual Studio Code · code");
    assert_eq!(data.state, "Editing main.rs (Rust)");
    assert!(
        data.small_image.ends_with("/rust.png"),
        "{}",
        data.small_image
    );
    assert_eq!(data.small_text, "Rust");
}
