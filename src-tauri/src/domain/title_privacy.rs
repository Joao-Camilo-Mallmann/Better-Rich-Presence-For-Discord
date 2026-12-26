//! Pure rules for whether window-title text may be published to Discord.
//!
//! A presence is visible to everyone who shares a server with the user, and a
//! window title can hold anything: an email address, a host name, a path, the
//! page open in a private window. Title text is withheld unless every rule
//! here allows it. [`publishable_title`] is the single decision point for both
//! generated presences and rule placeholders.

use crate::domain::browser::WindowPrivacy;

/// Catalog categories whose generated presence may name the window's subject
/// once the user has turned on `share_window_titles`.
const TITLE_CAPABLE_CATEGORIES: [&str; 5] =
    ["browser", "productivity", "design", "developer", "media"];

/// Catalog categories whose titles are mostly personal data (accounts, hosts,
/// paths, other people's names). They never publish title text, not even
/// through a rule placeholder.
const NEVER_TITLE_CATEGORIES: [&str; 6] = [
    "terminal",
    "remote",
    "mail",
    "communication",
    "gaming",
    "security",
];

/// Whether a generated presence for this category may carry title text after
/// the user has opted in.
pub fn category_may_share_title(category: &str) -> bool {
    TITLE_CAPABLE_CATEGORIES.contains(&category)
}

/// Whether this category never publishes title text, whatever the user chose.
pub fn category_never_shares_title(category: &str) -> bool {
    NEVER_TITLE_CATEGORIES.contains(&category)
}

/// Where the title text would be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleSource {
    /// A presence the app generates. Needs the user's `share_window_titles`
    /// opt-in.
    Generated { share_window_titles: bool },
    /// A `{title}` placeholder the user wrote in a rule for this app. The
    /// placeholder is the opt-in.
    RulePlaceholder,
}

/// The part of `title` that may be published: all of it, or nothing.
///
/// `browser_privacy` is `Some` for a browser window. `category` is the app's
/// catalog category, `security` for any privacy-sensitive app, or `generic`
/// for an app that is not in the catalog.
pub fn publishable_title<'a>(
    title: &'a str,
    category: &str,
    browser_privacy: Option<WindowPrivacy>,
    source: TitleSource,
) -> &'a str {
    // Editor presences are parsed from the title by the editor rules (file,
    // workspace, language) and are not governed by the sharing setting.
    if category == "editor" && matches!(source, TitleSource::Generated { .. }) {
        return title;
    }
    if category_never_shares_title(category) {
        return "";
    }
    let window_may_be_private = match browser_privacy {
        Some(privacy) => privacy != WindowPrivacy::Normal,
        // A browser that was not classified is treated as private.
        None => category == "browser",
    };
    if window_may_be_private {
        return "";
    }
    if let TitleSource::Generated {
        share_window_titles,
    } = source
    {
        if !share_window_titles || !category_may_share_title(category) {
            return "";
        }
    }
    if contains_sensitive_text(title) {
        return "";
    }
    title
}

/// Whether `text` contains something that identifies a person, an account, or
/// a machine: an email address or `user@host`, a URL, a filesystem path, a
/// host followed by a path, or an IPv4 address.
///
/// This catches structured identifiers only. It does not recognize names or
/// subjects, which is why title sharing is off unless the user turns it on.
pub fn contains_sensitive_text(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let found_by_marker = (0..chars.len()).any(|i| match chars[i] {
        '@' => is_letter_or_digit(before(&chars, i)) && is_letter_or_digit(chars.get(i + 1)),
        ':' => matches!(chars.get(i + 1), Some('/' | '\\')),
        '\\' => {
            chars.get(i + 1) == Some(&'\\') && chars.get(i + 2).is_some_and(|c| !c.is_whitespace())
        }
        '/' => starts_unix_path(&chars, i) || follows_host_name(&chars, i),
        _ => false,
    });
    found_by_marker || contains_ipv4_address(&chars)
}

fn before(chars: &[char], index: usize) -> Option<&char> {
    index.checked_sub(1).and_then(|i| chars.get(i))
}

fn is_letter_or_digit(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric())
}

/// A `/` that starts a path (`/home/user`, `~/clients`, `./run.sh`): it does
/// not follow a letter or digit, and a path segment follows it. `TCP/IP` and
/// `24/7` are not paths.
fn starts_unix_path(chars: &[char], slash: usize) -> bool {
    !is_letter_or_digit(before(chars, slash))
        && chars
            .get(slash + 1)
            .is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '_'))
}

/// A `/` that follows a dotted host name (`example.com/reset`).
fn follows_host_name(chars: &[char], slash: usize) -> bool {
    let start = chars[..slash]
        .iter()
        .rposition(|c| !(c.is_alphanumeric() || matches!(c, '.' | '-')))
        .map_or(0, |i| i + 1);
    let host = &chars[start..slash];
    let Some(last_dot) = host.iter().rposition(|c| *c == '.') else {
        return false;
    };
    let top_level = &host[last_dot + 1..];
    last_dot > 0
        && host[last_dot - 1].is_alphanumeric()
        && top_level.len() >= 2
        && top_level.iter().all(|c| c.is_alphabetic())
}

/// Four dot-separated numbers from 0 to 255 (`203.0.113.7`).
fn contains_ipv4_address(chars: &[char]) -> bool {
    let mut octets = 0;
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let digits: String = chars[start..i].iter().collect();
        let is_octet = digits.len() <= 3 && digits.parse::<u16>().is_ok_and(|n| n <= 255);
        octets = if is_octet { octets + 1 } else { 0 };
        if octets == 4 {
            return true;
        }
        let dot_then_digit =
            chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if dot_then_digit {
            i += 1;
        } else {
            octets = 0;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARING_ON: TitleSource = TitleSource::Generated {
        share_window_titles: true,
    };
    const SHARING_OFF: TitleSource = TitleSource::Generated {
        share_window_titles: false,
    };

    #[test]
    fn email_addresses_and_user_at_host_are_sensitive() {
        for text in [
            "Inbox - user@example.com - Outlook",
            "Invoice for user@example.com",
            "user@devbox: ~/projects/demo",
            "prod_db - postgres@db-host - DBeaver",
        ] {
            assert!(contains_sensitive_text(text), "{text}");
        }
    }

    #[test]
    fn urls_are_sensitive() {
        for text in [
            "https://intranet.example/reset?token=abc",
            "sftp://deploy@203.0.113.7 - FileZilla",
            "file:///home/someone/notes.html",
        ] {
            assert!(contains_sensitive_text(text), "{text}");
        }
    }

    #[test]
    fn filesystem_paths_are_sensitive() {
        for text in [
            r"C:\Users\someone\notes.txt - Tool",
            "D:/work/plan.md",
            "MINGW64:/c/work/demo",
            r"\\server\share\report.docx",
            "/home/someone/notes",
            "~/clients/acme - Tool",
            "notes.txt (~/projects/demo) - VIM",
            "./deploy.sh",
        ] {
            assert!(contains_sensitive_text(text), "{text}");
        }
    }

    #[test]
    fn hosts_with_a_path_and_ip_addresses_are_sensitive() {
        for text in [
            "example.com/reset",
            "intranet.example.org/people/someone",
            "192.168.0.1/login",
            "Connected to 203.0.113.7",
            "10.0.0.5:5432",
        ] {
            assert!(contains_sensitive_text(text), "{text}");
        }
    }

    #[test]
    fn ordinary_titles_are_not_sensitive() {
        for text in [
            "",
            "Roadmap Q3",
            "TCP/IP basics",
            "A/B testing, 24/7 support",
            "GitHub",
            "Meeting notes: Q3 plan",
            "main.rs - my-project",
            "AC/DC - Back in Black",
            "Yes / No",
            "10:30 standup",
            "Release notes for 10.0.26300.1",
            "Version 2.1.0",
            "@handle on a social site",
            "Talk @ the conference",
            "C# and F#",
        ] {
            assert!(!contains_sensitive_text(text), "{text}");
        }
    }

    #[test]
    fn categories_are_sorted_into_the_right_sets() {
        for category in ["browser", "productivity", "design", "developer", "media"] {
            assert!(category_may_share_title(category), "{category}");
            assert!(!category_never_shares_title(category), "{category}");
        }
        for category in [
            "terminal",
            "remote",
            "mail",
            "communication",
            "gaming",
            "security",
        ] {
            assert!(category_never_shares_title(category), "{category}");
            assert!(!category_may_share_title(category), "{category}");
        }
        for category in ["database", "data", "generic", "editor"] {
            assert!(!category_may_share_title(category), "{category}");
            assert!(!category_never_shares_title(category), "{category}");
        }
    }

    #[test]
    fn generated_titles_need_the_opt_in() {
        assert_eq!(
            publishable_title("Roadmap - Notes", "productivity", None, SHARING_OFF),
            ""
        );
        assert_eq!(
            publishable_title("Roadmap - Notes", "productivity", None, SHARING_ON),
            "Roadmap - Notes"
        );
        for category in ["design", "developer", "media"] {
            assert_eq!(
                publishable_title("Subject", category, None, SHARING_OFF),
                ""
            );
            assert_eq!(
                publishable_title("Subject", category, None, SHARING_ON),
                "Subject"
            );
        }
    }

    #[test]
    fn generated_titles_stay_generic_for_other_categories() {
        for category in ["database", "data", "gaming", "generic"] {
            assert_eq!(
                publishable_title("Report Q3", category, None, SHARING_ON),
                "",
                "{category}"
            );
        }
    }

    #[test]
    fn never_title_categories_withhold_on_every_path() {
        for category in [
            "terminal",
            "remote",
            "mail",
            "communication",
            "gaming",
            "security",
        ] {
            for source in [SHARING_ON, TitleSource::RulePlaceholder] {
                assert_eq!(
                    publishable_title("Plain title", category, None, source),
                    "",
                    "{category}"
                );
            }
        }
    }

    #[test]
    fn browser_titles_need_a_normal_window() {
        use WindowPrivacy::{Normal, Private, Unknown};
        let title = "GitHub — Mozilla Firefox";
        // Rows of the engine-behavior table: classification by source.
        assert_eq!(
            publishable_title(title, "browser", Some(Normal), SHARING_ON),
            title
        );
        assert_eq!(
            publishable_title(title, "browser", Some(Normal), SHARING_OFF),
            ""
        );
        assert_eq!(
            publishable_title(title, "browser", Some(Normal), TitleSource::RulePlaceholder),
            title
        );
        for privacy in [Private, Unknown] {
            for source in [SHARING_ON, TitleSource::RulePlaceholder] {
                assert_eq!(
                    publishable_title(title, "browser", Some(privacy), source),
                    "",
                    "{privacy:?}"
                );
            }
        }
        // A browser nobody classified is not trusted.
        assert_eq!(publishable_title(title, "browser", None, SHARING_ON), "");
        // A browser process the catalog files under another category.
        assert_eq!(
            publishable_title(
                title,
                "generic",
                Some(Unknown),
                TitleSource::RulePlaceholder
            ),
            ""
        );
    }

    #[test]
    fn rule_placeholders_do_not_need_the_setting_but_are_checked() {
        assert_eq!(
            publishable_title("Plan", "generic", None, TitleSource::RulePlaceholder),
            "Plan"
        );
        assert_eq!(
            publishable_title("Plan", "database", None, TitleSource::RulePlaceholder),
            "Plan"
        );
        assert_eq!(
            publishable_title(
                "Draft for user@example.com",
                "generic",
                None,
                TitleSource::RulePlaceholder
            ),
            ""
        );
    }

    #[test]
    fn sensitive_titles_are_withheld_whole() {
        assert_eq!(
            publishable_title(
                "Invoice for user@example.com - Notes",
                "productivity",
                None,
                SHARING_ON
            ),
            ""
        );
        assert_eq!(
            publishable_title(
                "192.168.0.1/login — Mozilla Firefox",
                "browser",
                Some(WindowPrivacy::Normal),
                SHARING_ON
            ),
            ""
        );
    }

    #[test]
    fn editor_titles_reach_the_editor_parsers_unchanged() {
        let title = "main.rs - my-project - Visual Studio Code";
        assert_eq!(publishable_title(title, "editor", None, SHARING_OFF), title);
        // A `{title}` placeholder in an editor rule is still checked.
        assert_eq!(
            publishable_title(
                r"C:\work\notes.txt - Notepad++",
                "editor",
                None,
                TitleSource::RulePlaceholder
            ),
            ""
        );
    }
}
