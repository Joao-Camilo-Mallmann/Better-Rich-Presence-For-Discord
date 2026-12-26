//! Priority list mode: which running program is shown.

use crate::domain::app_name::normalize_process_name;
use crate::domain::catalog::AppCatalog;
use crate::domain::rule::AppRule;
use crate::domain::rule_match::{match_rule, Program};

/// A running process as a process scan reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunningProcess {
    pub pid: u32,
    pub process_name: String,
    pub exe_path: Option<String>,
    pub aliases: Vec<String>,
}

/// The program chosen by [`select_priority_program`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedProgram {
    pub process_name: String,
    pub exe_path: Option<String>,
    pub aliases: Vec<String>,
    /// Every process of the program, lowest first. An app with many processes
    /// owns its window in only one of them.
    pub pids: Vec<u32>,
}

impl SelectedProgram {
    /// Whether a window belongs to this program. `names` are the names its
    /// window goes by: the process, the window class. A window can belong to a
    /// helper process (`steamwebhelper` for `steam`) or to one that is not
    /// visible (a sandboxed app); those are recognized by name. A process with
    /// this program's own name that was not selected is another program, such as
    /// a browser fork.
    pub fn owns_window(
        &self,
        pid: Option<u32>,
        names: &[&str],
        running: &[RunningProcess],
    ) -> bool {
        let is_same = |name: &str| program_key(name) == program_key(&self.process_name);
        let process = running.iter().find(|process| Some(process.pid) == pid);
        pid.is_some_and(|pid| self.pids.contains(&pid))
            || (!process.is_some_and(|process| is_same(&process.process_name))
                && names.iter().any(|name| is_same(name)))
    }
}

/// A name without `.exe` and without the `.bin` of a wrapped program.
fn program_key(name: &str) -> String {
    let name = normalize_process_name(name);
    name.strip_suffix(".bin").unwrap_or(&name).to_string()
}

/// The running program of the highest enabled rule. When several programs match
/// that rule, the focused one wins, then the one with the lowest process id, so
/// the choice does not change from one scan to the next. A game is passed over;
/// `is_game` is asked only for programs that have a rule.
pub fn select_priority_program(
    running: &[RunningProcess],
    focused_pid: Option<u32>,
    rules: &[AppRule],
    catalog: &AppCatalog,
    mut is_game: impl FnMut(&RunningProcess) -> bool,
) -> Option<SelectedProgram> {
    let mut candidates: Vec<(usize, String, &RunningProcess)> = running
        .iter()
        .filter_map(|process| {
            let program = Program::new(
                &process.process_name,
                process.exe_path.as_deref(),
                "",
                &process.aliases,
            );
            let rule = match_rule(rules, catalog, &program).filter(|rule| rule.enabled)?;
            if is_game(process) {
                return None;
            }
            let identity = match program.browser {
                Some(id) => id.to_string(),
                None => normalize_process_name(&process.process_name),
            };
            Some((rule.index, identity, process))
        })
        .collect();

    let highest = candidates.iter().map(|(index, ..)| *index).min()?;
    candidates.retain(|(index, ..)| *index == highest);
    candidates.sort_by_key(|(_, _, process)| process.pid);

    let (_, identity, _) = candidates
        .iter()
        .find(|(_, _, process)| Some(process.pid) == focused_pid)
        .or_else(|| candidates.first())?;
    let members: Vec<&RunningProcess> = candidates
        .iter()
        .filter(|(_, other, _)| other == identity)
        .map(|(_, _, process)| *process)
        .collect();
    let first = members.first()?;

    Some(SelectedProgram {
        process_name: first.process_name.clone(),
        exe_path: first.exe_path.clone(),
        aliases: first.aliases.clone(),
        pids: members.iter().map(|process| process.pid).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    fn process(pid: u32, name: &str) -> RunningProcess {
        RunningProcess {
            pid,
            process_name: name.to_string(),
            ..Default::default()
        }
    }

    fn rules(names: &[&str]) -> Vec<AppRule> {
        names
            .iter()
            .map(|name| AppRule::new(*name, *name, "", "", "auto"))
            .collect()
    }

    fn select(
        running: &[RunningProcess],
        focused: Option<u32>,
        rules: &[AppRule],
    ) -> Option<(String, Vec<u32>)> {
        select_priority_program(running, focused, rules, &catalog(), |_| false)
            .map(|program| (program.process_name, program.pids))
    }

    #[test]
    fn the_highest_rule_wins_with_all_its_processes() {
        let running = [
            process(30, "code.exe"),
            process(10, "firefox.exe"),
            process(20, "code.exe"),
        ];
        assert_eq!(
            select(&running, Some(10), &rules(&["code.exe", "firefox.exe"])),
            Some(("code.exe".to_string(), vec![20, 30]))
        );
    }

    #[test]
    fn disabled_rules_and_unknown_programs_are_skipped() {
        let running = [process(10, "code.exe"), process(20, "firefox.exe")];
        let mut list = rules(&["code.exe", "firefox.exe"]);
        list[0].enabled = false;
        assert_eq!(
            select(&running, None, &list),
            Some(("firefox.exe".to_string(), vec![20]))
        );
        assert_eq!(select(&running, None, &rules(&["gimp"])), None);
        assert_eq!(select(&running, None, &[]), None);
    }

    #[test]
    fn an_edge_rule_selects_edge() {
        let running = [process(10, "msedge.exe")];
        assert_eq!(
            select(&running, None, &rules(&["msedge.exe"])),
            Some(("msedge.exe".to_string(), vec![10]))
        );
    }

    #[test]
    fn the_focused_program_of_the_rule_wins_then_the_lowest_pid() {
        let running = [process(20, "gvim.exe"), process(10, "vim.exe")];
        let list = rules(&["vim.exe"]);
        assert_eq!(
            select(&running, Some(20), &list),
            Some(("gvim.exe".to_string(), vec![20]))
        );
        assert_eq!(
            select(&running, None, &list),
            Some(("vim.exe".to_string(), vec![10]))
        );
        let reversed: Vec<_> = running.iter().rev().cloned().collect();
        assert_eq!(
            select(&running, None, &list),
            select(&reversed, None, &list)
        );
    }

    #[test]
    fn a_browser_fork_is_not_selected_by_the_original_browsers_rule() {
        let helium = RunningProcess {
            exe_path: Some(
                r"C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe".to_string(),
            ),
            ..process(10, "chrome.exe")
        };
        let chrome = RunningProcess {
            exe_path: Some(r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string()),
            ..process(20, "chrome.exe")
        };
        let running = [helium, chrome];
        assert_eq!(
            select(&running, None, &rules(&["chrome.exe"])),
            Some(("chrome.exe".to_string(), vec![20]))
        );
        assert_eq!(
            select(&running, None, &rules(&["helium"])),
            Some(("chrome.exe".to_string(), vec![10]))
        );
    }

    #[test]
    fn a_game_is_passed_over() {
        let running = [
            process(10, "game"),
            process(20, "code"),
            process(30, "game"),
            process(40, "gimp"),
        ];
        let list = rules(&["game", "code"]);
        let mut asked = Vec::new();
        let selected = select_priority_program(&running, Some(10), &list, &catalog(), |p| {
            asked.push(p.pid);
            p.process_name == "game"
        });
        assert_eq!(selected.map(|s| s.process_name).as_deref(), Some("code"));
        // Only programs with a rule are looked at.
        assert!(!asked.contains(&40));

        // Another program with the same name is no game.
        let selected = select_priority_program(&running, None, &list, &catalog(), |p| p.pid == 10);
        assert_eq!(selected.map(|s| s.pids), Some(vec![30]));
    }

    #[test]
    fn a_window_of_a_helper_process_belongs_to_the_program() {
        let running = [
            process(10, "steam"),
            process(20, "steamwebhelper"),
            process(30, "gimp"),
        ];
        let steam =
            select_priority_program(&running, Some(20), &rules(&["steam"]), &catalog(), |_| {
                false
            })
            .expect("steam runs");
        assert!(steam.owns_window(Some(10), &["steam"], &running));
        assert!(steam.owns_window(Some(20), &["steamwebhelper", "steam"], &running));
        assert!(!steam.owns_window(Some(30), &["gimp"], &running));
        // A sandboxed app's process is not listed.
        assert!(steam.owns_window(Some(99), &["steam.bin"], &running));
        assert!(steam.owns_window(None, &["Steam"], &running));
        assert!(!steam.owns_window(None, &["gimp"], &running));
    }

    #[test]
    fn a_window_of_a_fork_with_the_same_name_belongs_to_the_fork() {
        let helium = RunningProcess {
            exe_path: Some("/opt/helium/chrome".to_string()),
            ..process(10, "chrome")
        };
        let running = [helium, process(20, "chrome")];
        let chrome = SelectedProgram {
            process_name: "chrome".to_string(),
            exe_path: None,
            aliases: Vec::new(),
            pids: vec![20],
        };
        assert!(chrome.owns_window(Some(20), &["chrome"], &running));
        assert!(!chrome.owns_window(Some(10), &["chrome"], &running));
    }

    #[test]
    fn a_wrapper_suffix_matches_through_its_alias() {
        let running = [RunningProcess {
            aliases: vec!["rocketchat-desktop".to_string()],
            ..process(10, "rocketchat-desktop.bin")
        }];
        assert_eq!(
            select(&running, None, &rules(&["rocketchat-desktop"])),
            Some(("rocketchat-desktop.bin".to_string(), vec![10]))
        );
    }
}
