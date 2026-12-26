//! Linux process identity (`/proc`) and the rule-driven process scan used by
//! the process-scan fallback and Max Priority Mode.

use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Lowercase file name of an executable path, without the ` (deleted)` suffix
/// the kernel appends when the binary was replaced on disk (e.g. after an update).
pub fn exe_file_name(path: &str) -> Option<String> {
    let path = path.trim().trim_end_matches(" (deleted)");
    let name = Path::new(path)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Full path of `/proc/<pid>/exe`, without a trailing ` (deleted)` suffix.
pub fn exe_path(pid: u32) -> Option<String> {
    let target = std::fs::read_link(format!("/proc/{}/exe", pid)).ok()?;
    let path = target
        .to_string_lossy()
        .trim()
        .trim_end_matches(" (deleted)")
        .to_string();
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

/// What a process was started with. Never logged: it can hold personal data.
pub fn arguments(pid: u32) -> Vec<String> {
    let Ok(line) = std::fs::read(format!("/proc/{}/cmdline", pid)) else {
        return Vec::new();
    };
    line.split(|byte| *byte == 0)
        .filter(|word| !word.is_empty())
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect()
}

/// The Windows program a Wine or Proton process runs. Its executable is Wine
/// itself; the program is the first argument (`S:\common\REPO\REPO.exe`).
pub fn windows_program(arguments: &[String]) -> Option<String> {
    let program = arguments.first()?;
    program
        .to_lowercase()
        .ends_with(".exe")
        .then(|| program.clone())
}

pub fn is_wine(process_name: &str) -> bool {
    process_name.starts_with("wine")
}

/// File name of `/proc/<pid>/exe`. `None` for kernel threads and for
/// processes of other users.
pub fn exe_name(pid: u32) -> Option<String> {
    let target = std::fs::read_link(format!("/proc/{}/exe", pid)).ok()?;
    exe_file_name(&target.to_string_lossy())
}

/// Kernel process name (`/proc/<pid>/comm`, truncated to 15 bytes by the kernel).
pub fn comm_name(pid: u32) -> Option<String> {
    let comm = std::fs::read_to_string(format!("/proc/{}/comm", pid)).ok()?;
    let comm = comm.trim().to_lowercase();
    if comm.is_empty() {
        None
    } else {
        Some(comm)
    }
}

/// The name used to identify a process: executable file name, else `comm`.
pub fn process_name(pid: u32) -> Option<String> {
    exe_name(pid).or_else(|| comm_name(pid))
}

/// Alternative names for an app, in matching order, excluding `primary`
/// and duplicates: `primary` without a `.bin` wrapper suffix, the window
/// class, the last segment of a reverse-DNS class (`com.discordapp.Discord`
/// → `discord`), and the kernel `comm` name.
pub fn build_aliases(primary: &str, class: &str, comm: Option<&str>) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Some(stripped) = primary.strip_suffix(".bin") {
        candidates.push(stripped.to_string());
    }
    candidates.push(class.to_string());
    if class.matches('.').count() >= 2 {
        if let Some(last) = class.rsplit('.').next() {
            candidates.push(last.to_string());
        }
    }
    if let Some(comm) = comm {
        candidates.push(comm.to_string());
    }

    let primary = primary.trim().to_lowercase();
    let mut aliases: Vec<String> = Vec::new();
    for candidate in candidates {
        let candidate = candidate.trim().to_lowercase();
        if candidate.is_empty() || candidate == primary || aliases.contains(&candidate) {
            continue;
        }
        aliases.push(candidate);
    }
    aliases
}

/// Parses the process `starttime` (field 22 in `/proc/<pid>/stat`, index 19 after `) `).
pub fn parse_proc_stat_starttime(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse::<u64>()
        .ok()
}

pub fn proc_starttime(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", pid)).ok()?;
    parse_proc_stat_starttime(&stat)
}

/// Lists running processes from `/proc`, caching each PID's `(starttime, name)`.
#[derive(Default)]
pub struct ProcessScanner {
    names: HashMap<u32, (u64, String)>,
}

impl ProcessScanner {
    /// Returns `(pid, name)` for every visible process owned by the current user.
    /// Names of PIDs with the same `starttime` are reused; reused or exited PIDs
    /// are refreshed or dropped.
    pub fn scan(&mut self) -> Vec<(u32, String)> {
        let Ok(my_uid) = std::fs::metadata("/proc/self").map(|m| m.uid()) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };

        let mut current = HashMap::with_capacity(self.names.len());
        for entry in entries.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };
            if entry.metadata().map(|m| m.uid()).ok() != Some(my_uid) {
                continue;
            }
            let starttime = proc_starttime(pid).unwrap_or(0);
            let name = match self.names.remove(&pid) {
                Some((cached_start, name)) if starttime != 0 && cached_start == starttime => name,
                _ => match process_name(pid) {
                    Some(name) => name,
                    None => continue,
                },
            };
            current.insert(pid, (starttime, name));
        }
        self.names = current;

        self.names
            .iter()
            .map(|(pid, (_, name))| (*pid, name.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wine_process_is_named_by_its_first_argument() {
        let arguments = |words: &[&str]| words.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let game = r"S:\common\REPO\REPO.exe";
        assert_eq!(
            windows_program(&arguments(&[game, "-x"])).as_deref(),
            Some(game)
        );
        assert_eq!(windows_program(&arguments(&["/usr/bin/wineserver"])), None);
        assert_eq!(windows_program(&[]), None);
        assert!(is_wine("wine64-preloader"));
        assert!(!is_wine("code"));
    }

    #[test]
    fn exe_file_name_handles_paths_and_deleted_suffix() {
        assert_eq!(
            exe_file_name("/usr/share/code/code").as_deref(),
            Some("code")
        );
        assert_eq!(
            exe_file_name("/usr/share/code/code (deleted)").as_deref(),
            Some("code")
        );
        assert_eq!(
            exe_file_name("/snap/notion-desktop/3/notion-desktop").as_deref(),
            Some("notion-desktop")
        );
        assert_eq!(
            exe_file_name("/app/discord/Discord").as_deref(),
            Some("discord")
        );
        assert_eq!(exe_file_name("/"), None);
    }

    #[test]
    fn aliases_are_deduplicated_and_exclude_primary() {
        assert_eq!(
            build_aliases("code", "Code", Some("code")),
            Vec::<String>::new()
        );
        assert_eq!(
            build_aliases("electron", "code", Some("electron")),
            vec!["code".to_string()]
        );
        assert_eq!(
            build_aliases(
                "rocketchat-desktop.bin",
                "rocket.chat",
                Some("rocketchat-desk")
            ),
            vec![
                "rocketchat-desktop".to_string(),
                "rocket.chat".to_string(),
                "rocketchat-desk".to_string()
            ]
        );
        assert_eq!(
            build_aliases("discord", "com.discordapp.Discord", None),
            vec!["com.discordapp.discord".to_string()]
        );
        assert_eq!(
            build_aliases("bwrap", "org.mozilla.firefox", None),
            vec!["org.mozilla.firefox".to_string(), "firefox".to_string()]
        );
        assert_eq!(build_aliases("code", "", None), Vec::<String>::new());
    }

    #[test]
    fn scanner_sees_the_current_process() {
        let mut scanner = ProcessScanner::default();
        let me = std::process::id();
        let first = scanner.scan();
        assert!(first
            .iter()
            .any(|(pid, name)| *pid == me && !name.is_empty()));
        // Second scan reuses the cache and still lists the process.
        let second = scanner.scan();
        assert!(second.iter().any(|(pid, _)| *pid == me));
    }

    #[test]
    fn parses_proc_stat_starttime_including_parens_in_comm() {
        let normal =
            "1234 (firefox) S 1 1234 1234 0 -1 4194304 100 0 0 0 10 5 0 0 20 0 12 0 772083 1000 50";
        assert_eq!(parse_proc_stat_starttime(normal), Some(772083));

        let tricky = "42 (Web Content (1)) S 1 42 42 0 -1 4194304 100 0 0 0 10 5 0 0 20 0 12 0 987654 1000 50";
        assert_eq!(parse_proc_stat_starttime(tricky), Some(987654));
    }
}
