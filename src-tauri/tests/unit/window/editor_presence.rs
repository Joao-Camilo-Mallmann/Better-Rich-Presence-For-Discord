//! Editor and IDE presences: file, workspace, language badge.

use super::support::*;
use crate::domain::presence::JSDELIVR_BASE;
use crate::domain::window_presence::*;

#[test]
fn test_ide_presence_resolves_catalog_icon() {
    let data = window_presence("code.exe", "main.rs - my-project - Visual Studio Code");
    assert_eq!(data.details, "Visual Studio Code · my-project");
    assert_eq!(data.state, "Editing main.rs (Rust)");
    assert_eq!(data.large_text, "Visual Studio Code");
    assert!(
        data.large_image.starts_with("https://cdn.jsdelivr.net/")
            && data.large_image.ends_with("/visualstudiocode.png"),
        "{}",
        data.large_image
    );
    assert_eq!(
        data.small_image,
        format!("https://{JSDELIVR_BASE}public/assets/icons/rust.png")
    );
    assert_eq!(data.small_text, "Rust");

    let data = window_presence("code.exe", "app.ts - ui - Cursor");
    assert_eq!(data.details, "Cursor · ui");
    assert_eq!(data.state, "Editing app.ts (TypeScript)");
    assert!(
        data.large_image.ends_with("/cursor.png"),
        "{}",
        data.large_image
    );
    assert!(
        data.small_image.starts_with("https://cdn.jsdelivr.net/")
            && data.small_image.ends_with("/typescript.png"),
        "{}",
        data.small_image
    );
    assert_eq!(data.small_text, "TypeScript");

    let data = window_presence("code.exe", "a.rs - w - VSCodium");
    assert!(
        data.large_image.starts_with("https://cdn.jsdelivr.net/")
            && data.large_image.ends_with("/vscodium.png"),
        "{}",
        data.large_image
    );
    assert!(
        data.small_image.starts_with("https://cdn.jsdelivr.net/")
            && data.small_image.ends_with("/rust.png"),
        "{}",
        data.small_image
    );

    let data = window_presence("code.exe", "test.unknown - ui - Cursor");
    assert_eq!(data.small_image, "");
    assert_eq!(data.small_text, "");
}

#[test]
fn a_renamed_editor_shows_the_name_the_user_gave_it() {
    let catalog = load_catalog();
    let shown = |process: &str, name: &str, title: &str| {
        let rules = [AppRule::new(process, name, "", "", "auto")];
        let window = detected(process, None, title);
        let view = window_view(&window, &rules, &catalog, false).unwrap();
        let data = view.presence(&catalog, None, None, true, 1);
        assert_eq!(data.state, "Editing main.rs (Rust)");
        (data.details, data.large_text)
    };
    let text = |details: &str, name: &str| (details.to_string(), name.to_string());
    let vscode = "main.rs - w - Visual Studio Code";
    assert_eq!(shown("code.exe", "Work", vscode), text("Work · w", "Work"));
    assert_eq!(
        shown("zed.exe", "My Zed", "w — main.rs"),
        text("My Zed · w", "My Zed")
    );
    // A name that came with the app is not the user's: the window knows better.
    assert_eq!(
        shown("code.exe", "Visual Studio Code", "main.rs - w - VSCodium"),
        text("VSCodium · w", "VSCodium")
    );
    assert_eq!(
        shown("code.exe", "Code", vscode),
        text("Visual Studio Code · w", "Visual Studio Code")
    );
}

#[test]
fn test_custom_vscode_rule_keeps_text_and_shows_language_badge() {
    let registry = load_catalog();
    let mut vscode = AppRule::new("code.exe", "VScode", "Coding", "Working", "auto");
    vscode.enabled = true;
    let data = prepared(rule_presence(
        &registry,
        &vscode,
        "code.exe",
        "App.tsx - Better-Rich-Presence - Visual Studio Code",
        None,
        true,
    ));
    assert_eq!(data.details, "VScode - Coding");
    assert_eq!(data.state, "Working");
    assert_eq!(data.large_text, "VScode");
    assert!(
        data.large_image.ends_with("/visualstudiocode.png"),
        "{}",
        data.large_image
    );
    assert_eq!(
        data.small_image,
        format!("https://{JSDELIVR_BASE}public/assets/icons/react.png")
    );
    assert_eq!(data.small_text, "TypeScript");
}

#[test]
fn test_custom_vscode_rule_substitutes_file_and_clears_badge_for_workspace_only() {
    let registry = load_catalog();
    let mut vscode = AppRule::new("code.exe", "VScode", "Hacking {file}", "Focused", "auto");
    vscode.enabled = true;
    let with_file = prepared(rule_presence(
        &registry,
        &vscode,
        "code.exe",
        "engine.rs - Better-Rich-Presence - Visual Studio Code",
        None,
        true,
    ));
    assert_eq!(with_file.details, "VScode - Hacking engine.rs");
    assert_eq!(with_file.state, "Focused");
    assert!(
        with_file.small_image.ends_with("/rust.png"),
        "{}",
        with_file.small_image
    );
    assert_eq!(with_file.small_text, "Rust");

    let workspace_only = prepared(rule_presence(
        &registry,
        &vscode,
        "code.exe",
        "my-app - Visual Studio Code",
        None,
        true,
    ));
    assert_eq!(workspace_only.small_image, "");
    assert_eq!(workspace_only.small_text, "");
}

#[test]
fn test_zed_and_jetbrains_rich_and_custom_presences() {
    let registry = load_catalog();

    let zed_rich = window_presence("zed.exe", "Better-Rich-Presence — engine.rs");
    assert_eq!(zed_rich.details, "Zed · Better-Rich-Presence");
    assert_eq!(zed_rich.state, "Editing engine.rs (Rust)");
    assert!(
        zed_rich.large_image.ends_with("/zedindustries.png"),
        "{}",
        zed_rich.large_image
    );
    assert!(
        zed_rich.small_image.ends_with("/rust.png"),
        "{}",
        zed_rich.small_image
    );
    assert_eq!(zed_rich.small_text, "Rust");

    let mut zed_rule = AppRule::new("zed.exe", "Zed", "Hacking {file}", "Focused", "auto");
    zed_rule.enabled = true;
    let zed_custom = prepared(rule_presence(
        &registry,
        &zed_rule,
        "zed.exe",
        "Better-Rich-Presence — engine.rs",
        None,
        true,
    ));
    assert_eq!(zed_custom.details, "Zed - Hacking engine.rs");
    assert_eq!(zed_custom.state, "Focused");
    assert!(
        zed_custom.small_image.ends_with("/rust.png"),
        "{}",
        zed_custom.small_image
    );
    assert_eq!(zed_custom.small_text, "Rust");

    let py_rich = window_presence("pycharm64.exe", "my-api – src/server.py [C:\\work\\my-api]");
    assert_eq!(py_rich.details, "PyCharm · my-api");
    assert_eq!(py_rich.state, "Editing server.py (Python)");
    assert!(
        py_rich.large_image.ends_with("/pycharm.png"),
        "{}",
        py_rich.large_image
    );
    assert!(
        py_rich.small_image.ends_with("/python.png"),
        "{}",
        py_rich.small_image
    );
    assert_eq!(py_rich.small_text, "Python");

    let mut py_rule = AppRule::new("pycharm64.exe", "PyCharm", "Coding", "Working", "auto");
    py_rule.enabled = true;
    let py_custom = prepared(rule_presence(
        &registry,
        &py_rule,
        "pycharm64.exe",
        "my-api – src/server.py [C:\\work\\my-api]",
        None,
        true,
    ));
    assert_eq!(py_custom.details, "PyCharm - Coding");
    assert_eq!(py_custom.state, "Working");
    assert!(
        py_custom.small_image.ends_with("/python.png"),
        "{}",
        py_custom.small_image
    );
    assert_eq!(py_custom.small_text, "Python");
}

#[test]
fn test_non_editor_browser_never_receives_language_badge() {
    let registry = load_catalog();
    let firefox = registry.find_app("firefox").unwrap();
    assert!(editor_window(Some(firefox), "main.rs - Cursor").is_none());

    let mut rule = AppRule::new("firefox", "Firefox", "Browsing", "Docs", "auto");
    rule.enabled = true;
    let data = prepared(rule_presence(
        &registry,
        &rule,
        "firefox",
        "main.rs - Cursor",
        None,
        true,
    ));
    assert_eq!(data.small_image, "");
    assert_eq!(data.small_text, "");
}
