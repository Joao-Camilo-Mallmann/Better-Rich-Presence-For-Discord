//! Which app and rule a foreground window resolves to.

use super::support::*;
use crate::services::engine::*;

#[test]
fn test_effective_name_without_aliases_is_unchanged() {
    let registry = AppRegistry::new();
    assert_eq!(
        resolve_effective_name("electron", &[], &[], &registry),
        "electron"
    );
}

#[test]
fn test_effective_name_prefers_rule_match_on_alias() {
    let registry = AppRegistry::new();
    let rules = vec![rule("code.exe", true)];
    let aliases = vec!["code".to_string()];
    assert_eq!(
        resolve_effective_name("electron", &aliases, &rules, &registry),
        "code"
    );
}

#[test]
fn test_effective_name_ignores_disabled_rules() {
    let registry = AppRegistry::new();
    let rules = vec![rule("my-tool", false)];
    let aliases = vec!["my-tool".to_string()];
    assert_eq!(
        resolve_effective_name("python3", &aliases, &rules, &registry),
        "python3"
    );
}

#[test]
fn test_effective_name_falls_back_to_catalog_alias() {
    let registry = AppRegistry::new();
    let aliases = vec!["discord".to_string()];
    assert_eq!(
        resolve_effective_name("electron", &aliases, &[], &registry),
        "discord"
    );
}

#[test]
fn test_effective_name_primary_wins_when_it_matches() {
    let registry = AppRegistry::new();
    let aliases = vec!["discord".to_string()];
    assert_eq!(
        resolve_effective_name("firefox", &aliases, &[], &registry),
        "firefox"
    );
}

#[test]
fn test_effective_name_no_match_keeps_primary() {
    let registry = AppRegistry::new();
    let aliases = vec!["some-unknown-class".to_string()];
    assert_eq!(
        resolve_effective_name("unknown-bin", &aliases, &[], &registry),
        "unknown-bin"
    );
}

#[test]
fn test_window_effective_name_disambiguates_helium_and_tor_and_operagx() {
    let registry = AppRegistry::new();
    let helium = WindowSnapshot {
        process_name: "chrome.exe".to_string(),
        exe_path: Some(
            r"C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe".to_string(),
        ),
        aliases: Vec::new(),
        window_title: "GitHub - Helium".to_string(),
        is_prioritized: false,
        foreground_app: None,
    };
    let effective = resolve_window_effective_name(&helium, &[], &registry);
    assert_eq!(effective, "helium");
    let app = registry.find_app(&effective).unwrap();
    assert_eq!(app.name, "Helium Browser");
    let data = prepared(fallback_presence(
        &registry,
        &effective,
        &helium.window_title,
        None,
        None,
        Some(app.name.clone()),
    ));
    assert_eq!(data.details, "Helium Browser");
    // Helium titles an incognito window like a normal one, so the page
    // title is never shown, even with title sharing on.
    assert_eq!(data.state, "Browsing the web");
    assert!(
        data.large_image.ends_with("/helium.png"),
        "{}",
        data.large_image
    );

    let tor = WindowSnapshot {
        process_name: "firefox.exe".to_string(),
        exe_path: Some(r"C:\Users\alice\Desktop\Tor Browser\Browser\firefox.exe".to_string()),
        aliases: Vec::new(),
        window_title: "DuckDuckGo — Tor Browser".to_string(),
        is_prioritized: false,
        foreground_app: None,
    };
    assert_eq!(
        resolve_window_effective_name(&tor, &[], &registry),
        "torbrowser"
    );

    let operagx = WindowSnapshot {
        process_name: "opera.exe".to_string(),
        exe_path: Some(r"C:\Users\alice\AppData\Local\Programs\Opera GX\opera.exe".to_string()),
        aliases: Vec::new(),
        window_title: "YouTube - Opera".to_string(),
        is_prioritized: false,
        foreground_app: None,
    };
    assert_eq!(
        resolve_window_effective_name(&operagx, &[], &registry),
        "operagx"
    );
}

#[test]
fn test_rule_matches_is_exe_and_case_insensitive() {
    assert!(rule_matches(&rule("Code.EXE", true), "code"));
    assert!(rule_matches(&rule("code", true), "code.exe"));
    assert!(!rule_matches(&rule("code", false), "code"));
}

#[test]
fn test_browser_fork_is_resolved_from_its_path_when_the_title_is_a_placeholder() {
    let registry = AppRegistry::new();
    let fork = detected("chromium", Some("/opt/helium/chromium"), "chromium");
    assert_eq!(
        resolve_window_effective_name(&fork, &[], &registry),
        "helium"
    );
}

#[test]
fn test_disabled_rules_suppress_presence_across_candidates() {
    let rules = vec![
        rule("code.exe", false),
        rule("spotify", false),
        rule("firefox", true),
        rule(CLAUDE_CODE_RULE_ID, false),
    ];

    assert!(is_disabled_by_rule("code", "code.exe", &[], &rules));
    assert!(is_disabled_by_rule(
        "electron",
        "electron",
        &["spotify".to_string()],
        &rules
    ));
    assert!(!is_disabled_by_rule("firefox", "firefox", &[], &rules));
    assert!(!is_disabled_by_rule("gimp", "gimp", &[], &rules));
    assert!(!is_disabled_by_rule(
        CLAUDE_CODE_RULE_ID,
        CLAUDE_CODE_RULE_ID,
        &[],
        &rules
    ));
}
