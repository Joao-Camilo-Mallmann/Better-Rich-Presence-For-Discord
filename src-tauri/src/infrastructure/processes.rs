//! The running programs a user can pick an app from.

use crate::domain::app_name::is_own_process;
use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::FoundApp;

/// Running programs without background services. A program with several
/// processes is listed once per process.
#[cfg(not(target_os = "linux"))]
pub fn running_programs(catalog: &AppCatalog) -> Vec<FoundApp> {
    use sysinfo::System;
    let mut sys = System::new();

    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        // The path tells browsers with a shared name apart.
        sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::Always),
    );

    let mut processes = Vec::new();
    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().into_owned();
        if !name.is_empty() {
            let lower_name = name.to_lowercase();

            // Filter common noisy OS background processes to keep picker clean
            if lower_name == "svchost.exe"
                || lower_name == "conhost.exe"
                || lower_name == "taskhostw.exe"
                || lower_name == "system idle process"
                || lower_name == "system"
                || lower_name == "registry"
                || lower_name == "smss.exe"
                || lower_name == "csrss.exe"
                || lower_name == "wininit.exe"
                || lower_name == "services.exe"
                || lower_name == "lsass.exe"
                || lower_name == "winlogon.exe"
                || is_own_process(&lower_name)
                || lower_name == "runtimebroker.exe"
                || lower_name == "ctfmon.exe"
                || lower_name == "searchhost.exe"
                || lower_name == "shellexperiencehost.exe"
                || lower_name == "startmenuexperiencehost.exe"
            {
                continue;
            }

            let path = process.exe().map(|path| path.to_string_lossy());
            processes.push(FoundApp::new(&name, path.as_deref(), None, catalog));
        }
    }
    processes
}

/// Linux: the current user's processes that have an executable (kernel
/// threads have none), named by executable file name, without desktop daemons.
#[cfg(target_os = "linux")]
pub fn running_programs(catalog: &AppCatalog) -> Vec<FoundApp> {
    use crate::infrastructure::activity::linux::process::{exe_name, exe_path};
    use std::os::unix::fs::MetadataExt;

    let Ok(my_uid) = std::fs::metadata("/proc/self").map(|m| m.uid()) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };

    let mut processes = Vec::new();
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        // `/proc/<pid>` is owned by the process's user.
        if entry.metadata().map(|m| m.uid()).ok() != Some(my_uid) {
            continue;
        }
        let Some(name) = exe_name(pid) else {
            continue;
        };
        if is_linux_background_process(&name) {
            continue;
        }
        // `foo.bin` wrappers display as "Foo"; rules still match `foo.bin`.
        let display_name = name
            .strip_suffix(".bin")
            .map(crate::domain::app_name::title_case_process_name);
        let path = exe_path(pid);
        processes.push(FoundApp::new(&name, path.as_deref(), display_name, catalog));
    }
    processes
}

/// Desktop daemons and helpers that never make sense as presence rules.
#[cfg(target_os = "linux")]
fn is_linux_background_process(name: &str) -> bool {
    const EXACT: &[&str] = &[
        "systemd",
        "sh",
        "bash",
        "zsh",
        "fish",
        "dash",
        "sudo",
        "bwrap",
        "gjs",
        "gjs-console",
        "wireplumber",
        "dconf-service",
        "gnome-shell",
        "gnome-session-binary",
        "gnome-session-ctl",
        "gnome-keyring-daemon",
        "gnome-shell-calendar-server",
        "mutter-x11-frames",
        "xwayland",
        "ssh-agent",
        "gpg-agent",
        "mpris-proxy",
        "update-notifier",
        "user-session-helper",
        "localsearch-3",
        "goa-daemon",
        "goa-identity-service",
        "kded5",
        "kded6",
        "kwin_wayland",
        "kwin_x11",
        "plasmashell",
        "chrome_crashpad_handler",
        "crashpad_handler",
        "qtwebengineprocess",
    ];
    const PREFIXES: &[&str] = &[
        "dbus-",
        "pipewire",
        "gsd-",
        "gvfs",
        "xdg-",
        "at-spi",
        "ibus",
        "evolution-",
        "tracker-",
        "snapd",
        "zeitgeist",
        "p11-kit",
        "polkit",
        "flatpak-",
        "obex",
        "gnome-remote-desktop",
        "gdm-",
        "gnome-session",
        "gcr-",
    ];
    is_own_process(name)
        || EXACT.contains(&name)
        || PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn linux_background_processes_are_filtered() {
        assert!(is_linux_background_process("dbus-daemon"));
        assert!(is_linux_background_process("xdg-desktop-portal-gnome"));
        assert!(is_linux_background_process("gsd-power"));
        assert!(is_linux_background_process("gnome-session-service"));
        assert!(is_linux_background_process("qtwebengineprocess"));
        assert!(!is_linux_background_process("firefox"));
        assert!(!is_linux_background_process("gnome-text-editor"));
        assert!(!is_linux_background_process("code"));
    }

    #[test]
    fn linux_process_list_has_no_kernel_threads() {
        let processes = running_programs(&crate::infrastructure::catalog::load_catalog());
        assert!(processes
            .iter()
            .all(|p| !p.process_name.starts_with("kworker")));
        assert!(processes.iter().all(|p| !p.process_name.contains('/')));
    }
}
