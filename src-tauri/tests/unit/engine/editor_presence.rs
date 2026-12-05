//! Editor and IDE presences: file, workspace, language badge.

use super::support::*;
use crate::domain::presence::JSDELIVR_BASE;
use crate::services::engine::*;

#[test]
fn test_ide_presence_resolves_catalog_icon() {
    let ctx = crate::services::title_parser::TitleParser::parse(
        "main.rs - my-project - Visual Studio Code",
    )
    .unwrap();
    let data = prepared(crate::services::activity_builder::ActivityBuilder::build(
        &ctx, 0,
    ));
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

    let ctx = crate::services::title_parser::TitleParser::parse("app.ts - ui - Cursor").unwrap();
    let data = prepared(crate::services::activity_builder::ActivityBuilder::build(
        &ctx, 0,
    ));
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

    let ctx = crate::services::title_parser::TitleParser::parse("a.rs - w - VSCodium").unwrap();
    let data = prepared(crate::services::activity_builder::ActivityBuilder::build(
        &ctx, 0,
    ));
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

    let ctx =
        crate::services::title_parser::TitleParser::parse("test.unknown - ui - Cursor").unwrap();
    let data = prepared(crate::services::activity_builder::ActivityBuilder::build(
        &ctx, 0,
    ));
    assert_eq!(data.small_image, "");
    assert_eq!(data.small_text, "");
}

#[test]
fn test_custom_vscode_rule_keeps_text_and_shows_language_badge() {
    let registry = AppRegistry::new();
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
    let registry = AppRegistry::new();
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
    let registry = AppRegistry::new();

    let zed_app = registry.find_app("zed.exe").unwrap();
    let (_, zed_ctx) = extract_editor_context(Some(zed_app), "Better-Rich-Presence — engine.rs");
    let zed_rich = prepared(build_editor_presence(
        zed_app,
        None,
        None,
        None,
        &zed_ctx.unwrap(),
        1234,
    ));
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

    let pycharm_app = registry.find_app("pycharm64.exe").unwrap();
    let (_, py_ctx) = extract_editor_context(
        Some(pycharm_app),
        "my-api – src/server.py [C:\\work\\my-api]",
    );
    let py_rich = prepared(build_editor_presence(
        pycharm_app,
        None,
        None,
        None,
        &py_ctx.unwrap(),
        0,
    ));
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
    let registry = AppRegistry::new();
    let firefox = registry.find_app("firefox").unwrap();
    let (ide_ctx, editor_ctx) = extract_editor_context(Some(firefox), "main.rs - Cursor");
    assert!(ide_ctx.is_none());
    assert!(editor_ctx.is_none());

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
