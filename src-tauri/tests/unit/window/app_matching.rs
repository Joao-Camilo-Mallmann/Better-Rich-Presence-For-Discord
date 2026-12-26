//! Which app and rule a foreground window resolves to.

use super::support::*;
use crate::domain::window_presence::*;

#[test]
fn test_effective_name_without_aliases_is_unchanged() {
    let registry = load_catalog();
    assert_eq!(
        resolve_effective_name("electron", &[], &[], &registry),
        "electron"
    );
}

#[test]
fn test_effective_name_prefers_rule_match_on_alias() {
    let registry = load_catalog();
    let rules = vec![rule("code.exe", true)];
    let aliases = vec!["code".to_string()];
    assert_eq!(
        resolve_effective_name("electron", &aliases, &rules, &registry),
        "code"
    );
}

#[test]
fn test_effective_name_ignores_disabled_rules() {
    let registry = load_catalog();
    let rules = vec![rule("my-tool", false)];
    let aliases = vec!["my-tool".to_string()];
    assert_eq!(
        resolve_effective_name("python3", &aliases, &rules, &registry),
        "python3"
    );
}

#[test]
fn test_effective_name_falls_back_to_catalog_alias() {
    let registry = load_catalog();
    let aliases = vec!["discord".to_string()];
    assert_eq!(
        resolve_effective_name("electron", &aliases, &[], &registry),
        "discord"
    );
}

#[test]
fn test_effective_name_primary_wins_when_it_matches() {
    let registry = load_catalog();
    let aliases = vec!["discord".to_string()];
    assert_eq!(
        resolve_effective_name("firefox", &aliases, &[], &registry),
        "firefox"
    );
}

#[test]
fn test_effective_name_no_match_keeps_primary() {
    let registry = load_catalog();
    let aliases = vec!["some-unknown-class".to_string()];
    assert_eq!(
        resolve_effective_name("unknown-bin", &aliases, &[], &registry),
        "unknown-bin"
    );
}

#[test]
fn test_window_effective_name_disambiguates_helium_and_tor_and_operagx() {
    let registry = load_catalog();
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
fn test_browser_fork_is_resolved_from_its_path_when_the_title_is_a_placeholder() {
    let registry = load_catalog();
    let fork = detected("chromium", Some("/opt/helium/chromium"), "chromium");
    assert_eq!(
        resolve_window_effective_name(&fork, &[], &registry),
        "helium"
    );
}

fn matched(snapshot: &WindowSnapshot, rules: &[AppRule]) -> Option<(usize, bool)> {
    window_rule(snapshot, rules, &load_catalog()).map(|rule| (rule.index, rule.enabled))
}

#[test]
fn a_picker_rule_for_edge_applies_to_edge() {
    let edge = detected(
        "msedge.exe",
        Some(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        "Docs - Profile 1 - Microsoft Edge",
    );
    assert_eq!(matched(&edge, &[rule("msedge.exe", true)]), Some((0, true)));
    // A private window has the same rule; its title is withheld elsewhere.
    let private = detected(
        "msedge.exe",
        None,
        "Mail - [InPrivate] - Microsoft\u{200b} Edge",
    );
    assert_eq!(
        matched(&private, &[rule("msedge.exe", true)]),
        Some((0, true))
    );
}

#[test]
fn a_disabled_rule_hides_every_executable_of_its_app() {
    let teams = detected("ms-teams.exe", None, "Chat | Microsoft Teams");
    assert_eq!(
        matched(&teams, &[rule("teams.exe", false)]),
        Some((0, false))
    );
}

#[test]
fn chrome_and_excel_are_themselves_without_a_rule() {
    let registry = load_catalog();
    let chrome = detected("chrome.exe", None, "Sample Page - Google Chrome");
    let effective = resolve_window_effective_name(&chrome, &[], &registry);
    let app = registry.find_app(&effective).unwrap();
    assert_eq!(
        (app.id.as_str(), app.category.as_str()),
        ("chrome", "browser")
    );

    let excel = registry.find_app("excel.exe").unwrap();
    assert_eq!(
        (excel.id.as_str(), excel.category.as_str()),
        ("excel", "productivity")
    );
    // Its document name stays hidden until the user shares window titles.
    let title = "Salaries.xlsx - Excel";
    let state = |share| {
        format_app_presence(
            &excel.category,
            &excel.id,
            &excel.name,
            titles(&registry, "excel.exe", title, share).generated(title),
        )
    };
    assert_eq!(state(false), "Working");
    assert_eq!(state(true), "Working on Salaries.xlsx");
}

#[test]
fn an_unlisted_program_with_a_short_non_ascii_name_is_shown() {
    let registry = load_catalog();
    let data = fallback_presence(&registry, "文字", "", None, None, None);
    assert_eq!(data.details, "文字");
}
