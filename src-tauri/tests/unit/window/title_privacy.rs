//! Window-title privacy: opt-in, per-app override, never-title apps, private windows.

use super::support::*;
use crate::domain::window_presence::*;

#[test]
fn test_each_app_can_override_the_title_setting() {
    let firefox = "GitHub — Mozilla Firefox";
    // On for this app while the setting is off.
    let data = default_rule("firefox.exe", Some(true), false, firefox);
    assert_eq!(data.details, "My App");
    assert_eq!(data.state, "Browsing GitHub");
    // Off for this app while the setting is on.
    let notion = "Roadmap - Notion";
    assert_eq!(
        default_rule("notion.exe", Some(false), true, notion).state,
        "Working"
    );
    // No choice: the setting decides.
    assert_eq!(
        default_rule("notion.exe", None, true, notion).state,
        "Working on Roadmap"
    );
    assert_eq!(
        default_rule("notion.exe", None, false, notion).state,
        "Working"
    );

    // The choice does not unlock a locked app or a private window.
    for (process, title, without_title) in [
        (
            "windowsterminal.exe",
            "user@devbox: ~/projects/demo",
            "Using the terminal",
        ),
        ("outlook.exe", "Inbox - Outlook", "Checking email"),
        (
            "brave.exe",
            "Lab results - Patient Portal - Brave",
            "Browsing the web",
        ),
        (
            "chrome.exe",
            "Sample Page - Google Chrome",
            "Browsing the web",
        ),
        (
            "firefox.exe",
            "Portal — Mozilla Firefox — navegação privativa",
            "Browsing the web",
        ),
        (
            "notion.exe",
            "Invoice for user@example.com - Notion",
            "Working",
        ),
    ] {
        assert_eq!(
            default_rule(process, Some(true), true, title).state,
            without_title,
            "{process}"
        );
    }

    // Custom text stays whatever the choice is.
    let registry = load_catalog();
    let mut custom = AppRule::new("firefox.exe", "My App", "Reading", "Quietly", "auto");
    custom.share_window_title = Some(true);
    let data = build_presence_from_rule(
        &registry,
        &custom,
        "firefox.exe",
        firefox,
        titles(&registry, "firefox.exe", firefox, true),
        None,
        true,
    );
    assert_eq!(data.details, "My App - Reading");
    assert_eq!(data.state, "Quietly");
}

#[test]
fn test_window_titles_are_withheld_until_the_user_opts_in() {
    let firefox = generated("firefox", "GitHub — Mozilla Firefox", false);
    assert_eq!(firefox.details, "Firefox");
    assert_eq!(firefox.state, "Browsing the web");
    assert_eq!(
        generated("firefox", "GitHub — Mozilla Firefox", true).state,
        "Browsing GitHub"
    );

    assert_eq!(
        generated("notion", "Roadmap - Notion", false).state,
        "Working"
    );
    assert_eq!(
        generated("notion", "Roadmap - Notion", true).state,
        "Working on Roadmap"
    );
    assert_eq!(
        generated("figma", "Landing page - Figma", false).state,
        "Designing"
    );
    assert_eq!(
        generated("postman", "Orders API - Postman", false).state,
        "Developing"
    );
    assert_eq!(
        generated("vlc", "song.mp3 - VLC media player", false).state,
        "Playing media"
    );

    // Apps outside the catalog stay generic whatever the setting is.
    assert_eq!(generated("my-tool", "Report Q3", true).state, "Active");
    assert_eq!(
        generated("dbeaver", "orders - DBeaver", true).state,
        "Active"
    );
}

#[test]
fn test_terminal_remote_mail_and_chat_apps_never_show_titles() {
    let terminal = generated("windowsterminal", "user@devbox: ~/projects/demo", true);
    assert_eq!(terminal.details, "Windows Terminal");
    assert_eq!(terminal.state, "Using the terminal");
    assert_eq!(
        generated("powershell", "Administrator: Windows PowerShell", true).state,
        "Using the terminal"
    );
    assert_eq!(
        generated("filezilla", "sftp://deploy@203.0.113.7 - FileZilla", true).state,
        "Working on a remote machine"
    );
    assert_eq!(
        generated("putty", "devbox - PuTTY", true).state,
        "Working on a remote machine"
    );
    assert_eq!(
        generated("outlook", "Inbox - user@example.com - Outlook", true).state,
        "Checking email"
    );
    assert_eq!(
        generated("thunderbird", "Inbox - Mozilla Thunderbird", true).state,
        "Checking email"
    );
    assert_eq!(
        generated("slack", "general - Team - Slack", true).state,
        "Chatting / In a call"
    );

    // A rule placeholder does not get around it, even with a harmless title.
    for process in [
        "windowsterminal.exe",
        "putty.exe",
        "outlook.exe",
        "slack.exe",
    ] {
        let data = ruled(process, "Busy", "{title}", "Plain title");
        assert_eq!(data.details, "My App - Busy", "{process}");
        assert_eq!(data.state, "", "{process}");
    }
}

#[test]
fn test_sensitive_title_text_is_withheld_whole() {
    assert_eq!(
        generated("notion", "Invoice for user@example.com - Notion", true).state,
        "Working"
    );
    assert_eq!(
        generated(
            "firefox",
            "https://intranet.example/reset?token=abc — Mozilla Firefox",
            true
        )
        .state,
        "Browsing the web"
    );
    assert_eq!(
        generated("firefox", "192.168.0.1/login — Mozilla Firefox", true).state,
        "Browsing the web"
    );
    assert_eq!(
        generated("postman", r"C:\Users\someone\notes.txt - Postman", true).state,
        "Developing"
    );
    assert_eq!(
        generated("postman", "~/clients/acme - Postman", true).state,
        "Developing"
    );

    let data = ruled(
        "notes-app",
        "Writing {title}",
        "Focus mode",
        "Draft for user@example.com",
    );
    assert_eq!(data.details, "My App - Writing");
    assert_eq!(data.state, "Focus mode");
}

#[test]
fn test_rule_title_placeholder_does_not_need_the_setting() {
    // `rule_presence` builds the context with sharing off.
    let data = ruled("notes-app", "Writing {title}", "Focus mode", "Plan");
    assert_eq!(data.details, "My App - Writing Plan");
    // `{file}` for an app that is not an editor is the generated line, so
    // it follows the setting.
    let data = ruled("notion", "Notes", "{file}", "Roadmap - Notion");
    assert_eq!(data.state, "Working");
}

#[test]
fn test_private_browser_windows_are_suppressed_or_shown_without_titles() {
    let registry = load_catalog();
    // No rule: a private window shows nothing, in any language.
    for title in [
        "Medical Portal — Mozilla Firefox Private Browsing",
        "Portal — Mozilla Firefox — navegação privativa",
    ] {
        assert!(
            titles(&registry, "firefox", title, true).suppresses_presence(),
            "{title}"
        );
    }
    assert!(titles(
        &registry,
        "edge",
        "Mail - [InPrivate] - Microsoft\u{200b} Edge",
        true
    )
    .suppresses_presence());
    assert!(
        titles(&registry, "torbrowser", "DuckDuckGo — Tor Browser", true).suppresses_presence()
    );
    assert!(titles(
        &registry,
        "1password.exe",
        "Personal Vault — 1Password",
        true
    )
    .suppresses_presence());
    assert!(!titles(&registry, "firefox", "GitHub — Mozilla Firefox", true).suppresses_presence());

    // With a rule the static text stays and the title is left out.
    let private = ruled(
        "firefox.exe",
        "Browsing",
        "{title}",
        "Medical Portal — Mozilla Firefox Private Browsing",
    );
    assert_eq!(private.details, "My App - Browsing");
    assert_eq!(private.state, "");
    let normal = ruled(
        "firefox.exe",
        "Browsing",
        "{title}",
        "GitHub — Mozilla Firefox",
    );
    assert_eq!(normal.state, "GitHub — Mozilla Firefox");

    // Password managers: the rule's text, never the vault name.
    for process in ["1password.exe", "keepassxc"] {
        let data = ruled(process, "Busy", "{title}", "Personal Vault");
        assert_eq!(data.state, "", "{process}");
    }
}

#[test]
fn test_browsers_that_cannot_signal_private_windows_never_show_page_titles() {
    let registry = load_catalog();
    // Brave titles an incognito window like a normal one.
    let title = "Lab results - Patient Portal - Brave";
    let context = titles(&registry, "brave", title, true);
    assert_eq!(context.browser_privacy, Some(WindowPrivacy::Unknown));
    assert!(!context.suppresses_presence());
    let data = generated("brave", title, true);
    assert_eq!(data.details, "Brave Browser");
    assert_eq!(data.state, "Browsing the web");
    assert_eq!(ruled("brave.exe", "Browsing", "{title}", title).state, "");

    // Captured: Chrome and Helium incognito titles equal the normal ones.
    for (process, title) in [
        ("chrome.exe", "Sample Page - Google Chrome"),
        ("helium", "Sample Page - Helium"),
        ("vivaldi", "Sample Page - Vivaldi"),
        ("opera", "Sample Page - Opera"),
    ] {
        assert_eq!(
            titles(&registry, process, title, true).browser_privacy,
            Some(WindowPrivacy::Unknown),
            "{process}"
        );
        assert!(
            !generated(process, title, true)
                .state
                .contains("Sample Page"),
            "{process}"
        );
        assert_eq!(
            ruled(process, "Browsing", "{title}", title).state,
            "",
            "{process}"
        );
    }
}

#[test]
fn an_editor_title_never_shows_the_computer_or_a_folder_path() {
    for (process, title) in [
        // The default title of Emacs.
        ("emacs.exe", "emacs@DEVBOX"),
        ("emacs.exe", "emacs@devbox.example.lan"),
        (
            "atom.exe",
            "main.rs — C:\\Users\\someone\\clients\\acme — Atom",
        ),
        ("atom.exe", "main.rs — ~/clients/acme — Atom"),
        (
            "code.exe",
            "main.rs - /home/someone/acme - Visual Studio Code",
        ),
    ] {
        let data = window_presence(process, title);
        let text = format!("{} {}", data.details, data.state).to_lowercase();
        for private in ["devbox", "someone", "clients", "acme"] {
            assert!(!text.contains(private), "{title}: {text}");
        }
    }
    // A known file type keeps its name, whatever else it holds.
    let data = window_presence("code.exe", "logo@2x.ts - site - Visual Studio Code");
    assert_eq!(data.state, "Editing logo@2x.ts (TypeScript)");
}
