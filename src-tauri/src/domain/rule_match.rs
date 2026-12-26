//! Which rule applies to a running program. The engine, the window watchers and
//! the Claude Code ranking all ask here, so they always agree.

use crate::domain::app_name::normalize_process_name;
use crate::domain::browser::disambiguate_browser;
use crate::domain::catalog::AppCatalog;
use crate::domain::claude_code::CLAUDE_CODE_RULE_ID;
use crate::domain::rule::AppRule;

/// A running program as detection names it.
#[derive(Debug, Clone, Copy)]
pub struct Program<'a> {
    pub process_name: &'a str,
    /// Other names of the same program, such as the Linux window class.
    pub aliases: &'a [String],
    /// Catalog id of the browser this program really is, when it is one.
    pub browser: Option<&'static str>,
}

impl<'a> Program<'a> {
    pub fn new(
        process_name: &'a str,
        exe_path: Option<&str>,
        window_title: &str,
        aliases: &'a [String],
    ) -> Self {
        Self {
            process_name,
            aliases,
            browser: disambiguate_browser(process_name, exe_path, window_title),
        }
    }

    /// The browser id when this program runs under another browser's name
    /// (Helium as `chrome.exe`, Tor Browser as `firefox`).
    pub fn browser_fork(&self, catalog: &AppCatalog) -> Option<&'static str> {
        let id = self.browser?;
        let owner = catalog.find_app(self.process_name)?;
        (owner.id != id).then_some(id)
    }
}

/// Position of the rule that applies to a program, and whether it is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleMatch {
    pub index: usize,
    pub enabled: bool,
}

/// The rule for `program`. A rule with exactly one of its names wins, enabled or
/// not; otherwise a rule for the same catalog entry applies. Among equals an
/// enabled rule wins, then list order.
///
/// A browser fork is matched only by its own name: its process name and aliases
/// say the original browser, whose rule must not show it. They can still hide it
/// through a disabled rule.
pub fn match_rule(rules: &[AppRule], catalog: &AppCatalog, program: &Program) -> Option<RuleMatch> {
    let detected: Vec<String> = std::iter::once(program.process_name)
        .chain(program.aliases.iter().map(String::as_str))
        .map(normalize_process_name)
        .filter(|name| !name.is_empty())
        .collect();

    if let Some(id) = program.browser_fork(catalog) {
        return find(rules, catalog, &[id.to_string()]).or_else(|| {
            best(rules, |name| detected.iter().any(|d| d == name)).filter(|rule| !rule.enabled)
        });
    }

    let mut names = detected;
    names.extend(program.browser.map(str::to_string));
    find(rules, catalog, &names)
}

fn find(rules: &[AppRule], catalog: &AppCatalog, names: &[String]) -> Option<RuleMatch> {
    best(rules, |name| names.iter().any(|n| n == name)).or_else(|| {
        let ids: Vec<&str> = names
            .iter()
            .filter_map(|name| catalog.find_app(name))
            .map(|app| app.id.as_str())
            .collect();
        best(rules, |name| {
            catalog
                .find_app(name)
                .is_some_and(|app| ids.contains(&app.id.as_str()))
        })
    })
}

/// First enabled rule whose normalized name passes `matches`, else the first
/// disabled one. The reserved Claude Code entry never names a process.
fn best(rules: &[AppRule], matches: impl Fn(&str) -> bool) -> Option<RuleMatch> {
    let mut disabled = None;
    for (index, rule) in rules.iter().enumerate() {
        let name = normalize_process_name(&rule.process_name);
        if name == CLAUDE_CODE_RULE_ID || !matches(&name) {
            continue;
        }
        let found = RuleMatch {
            index,
            enabled: rule.enabled,
        };
        if rule.enabled {
            return Some(found);
        }
        disabled.get_or_insert(found);
    }
    disabled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    const HELIUM: &str = r"C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe";

    fn rules(list: &[(&str, bool)]) -> Vec<AppRule> {
        list.iter()
            .map(|(name, enabled)| {
                let mut rule = AppRule::new(*name, *name, "", "", "auto");
                rule.enabled = *enabled;
                rule
            })
            .collect()
    }

    fn matched(list: &[(&str, bool)], program: Program) -> Option<(usize, bool)> {
        match_rule(&rules(list), &catalog(), &program).map(|m| (m.index, m.enabled))
    }

    fn named(name: &str) -> Program<'_> {
        Program::new(name, None, "", &[])
    }

    #[test]
    fn exact_names_ignore_case_and_exe() {
        assert_eq!(
            matched(&[("Code.EXE", true)], named("code")),
            Some((0, true))
        );
        assert_eq!(
            matched(&[("code", true)], named("code.exe")),
            Some((0, true))
        );
        assert_eq!(matched(&[("code", false)], named("code")), Some((0, false)));
        assert_eq!(matched(&[("code", true)], named("cursor")), None);
        assert_eq!(matched(&[("code", true)], named("")), None);
    }

    #[test]
    fn an_edge_rule_from_the_picker_matches_edge() {
        let edge = Program::new("msedge.exe", None, "Docs - Profile 1 - Microsoft Edge", &[]);
        assert_eq!(edge.browser, Some("edge"));
        assert_eq!(matched(&[("msedge.exe", true)], edge), Some((0, true)));
        assert_eq!(matched(&[("microsoft-edge", true)], edge), None);
        assert_eq!(matched(&[("edge", true)], edge), Some((0, true)));
    }

    #[test]
    fn one_rule_covers_the_executables_of_its_app() {
        assert_eq!(
            matched(&[("teams.exe", false)], named("ms-teams.exe")),
            Some((0, false))
        );
        assert_eq!(
            matched(&[("firefox-esr", true)], named("firefox.exe")),
            Some((0, true))
        );
    }

    #[test]
    fn an_exact_rule_beats_the_catalog() {
        assert_eq!(
            matched(
                &[("powershell.exe", true), ("pwsh.exe", false)],
                named("pwsh.exe")
            ),
            Some((1, false))
        );
    }

    #[test]
    fn an_enabled_rule_beats_a_disabled_one_of_the_same_kind() {
        let aliases = ["spotify".to_string()];
        let program = Program::new("electron", None, "", &aliases);
        assert_eq!(
            matched(&[("electron", false), ("spotify", true)], program),
            Some((1, true))
        );
    }

    #[test]
    fn aliases_count_as_names() {
        let aliases = ["discord".to_string(), "ms-teams".to_string()];
        let program = Program::new("electron", None, "", &aliases);
        assert_eq!(matched(&[("discord", true)], program), Some((0, true)));
        assert_eq!(matched(&[("teams.exe", true)], program), Some((0, true)));
    }

    #[test]
    fn a_browser_fork_is_matched_only_by_its_own_name() {
        let helium = Program::new("chrome.exe", Some(HELIUM), "GitHub - Helium", &[]);
        assert_eq!(matched(&[("chrome.exe", true)], helium), None);
        assert_eq!(
            matched(&[("chrome.exe", true), ("helium", true)], helium),
            Some((1, true))
        );
        // Its own disabled rule hides it, whatever the Chrome rule says.
        assert_eq!(
            matched(&[("chrome.exe", true), ("helium", false)], helium),
            Some((1, false))
        );
        // A disabled Chrome rule keeps hiding it unless it has its own rule.
        assert_eq!(matched(&[("chrome.exe", false)], helium), Some((0, false)));
        assert_eq!(
            matched(&[("chrome.exe", false), ("helium", true)], helium),
            Some((1, true))
        );
    }

    #[test]
    fn a_firefox_rule_never_shows_tor_browser() {
        let aliases = ["firefox".to_string()];
        let tor = Program::new("firefox", None, "DuckDuckGo — Tor Browser", &aliases);
        assert_eq!(tor.browser, Some("torbrowser"));
        assert_eq!(matched(&[("firefox", true)], tor), None);
    }

    #[test]
    fn the_reserved_claude_code_entry_never_names_a_process() {
        for process in ["claude_code", "claude-code"] {
            assert_eq!(matched(&[("claude_code", true)], named(process)), None);
        }
    }

    #[test]
    fn an_entry_without_executables_matches_nothing() {
        assert_eq!(
            matched(&[("lookerstudio", true)], named("chrome.exe")),
            None
        );
    }
}
