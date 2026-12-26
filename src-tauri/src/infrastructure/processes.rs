//! The running programs a user can pick an app from.

use crate::domain::app_name::{is_own_process, normalize_process_name};
use crate::domain::catalog::AppCatalog;
use crate::domain::discovery::FoundApp;

/// The best window a program has.
#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum AppWindow {
    None,
    /// Windows keeps it from the screen: a suspended Store app, or a window on
    /// another virtual desktop.
    Hidden,
    /// On the screen or minimized.
    Open,
}

/// Windows: whether a running program is an app and not a service or a helper.
/// There are too many of those to name, so a program has to qualify: the catalog
/// knows it, or it has a window. A part of Windows needs an open one, because
/// Windows keeps hidden windows of its own ready.
#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn is_windows_app(
    name: &str,
    exe_path: Option<&str>,
    window: AppWindow,
    catalog: &AppCatalog,
) -> bool {
    // Only frames the windows of Store apps.
    const STORE_APP_HOST: &str = "applicationframehost";
    if is_own_process(name) || normalize_process_name(name) == STORE_APP_HOST {
        return false;
    }
    let in_windows_folder = exe_path.is_some_and(|path| {
        path.to_lowercase()
            .split_once(":\\")
            .is_some_and(|(_, path)| path.starts_with("windows\\"))
    });
    let has_window = match window {
        AppWindow::None => false,
        AppWindow::Hidden => !in_windows_folder,
        AppWindow::Open => true,
    };
    has_window || catalog.find_app(name).is_some()
}

/// Linux: whether systemd runs a program as a service of the desktop or as a
/// background service. `cgroup` is the text of `/proc/<pid>/cgroup`.
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn is_background_cgroup(cgroup: &str) -> bool {
    // Services that start apps, which can stay in the service's unit.
    const STARTS_APPS: [&str; 7] = [
        "dbus",
        "org.gnome.Shell",
        "plasma-dolphin",
        "plasma-kwin",
        "plasma-plasmashell",
        "wayland-wm@",
        "xdg-desktop-portal",
    ];
    cgroup.lines().any(|line| {
        let mut parts = line.split('/');
        parts.any(|part| matches!(part, "session.slice" | "background.slice"))
            // What a terminal starts is in a scope, not in a service.
            && parts
                .find(|part| !part.ends_with(".slice"))
                .is_some_and(|unit| {
                    unit.ends_with(".service")
                        && !STARTS_APPS.iter().any(|name| unit.starts_with(name))
                })
    })
}

/// The processes with an app window: visible, with a title, not owned by another
/// window and not a tool window. Titles can hold personal data and are not read.
#[cfg(target_os = "windows")]
fn app_windows() -> std::collections::HashMap<u32, AppWindow> {
    use std::collections::HashMap;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowExW, GetWindow, GetWindowLongW, GetWindowTextLengthW,
        GetWindowThreadProcessId, IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_TOOLWINDOW,
    };

    /// Whether Windows keeps a window that counts as visible from the screen.
    unsafe fn is_cloaked(window: HWND) -> bool {
        let mut cloaked = 0u32;
        let size = std::mem::size_of_val(&cloaked) as u32;
        let value = &mut cloaked as *mut u32 as *mut _;
        DwmGetWindowAttribute(window, DWMWA_CLOAKED, value, size).is_ok() && cloaked != 0
    }

    unsafe extern "system" fn collect(window: HWND, found: LPARAM) -> BOOL {
        let found = &mut *(found.0 as *mut HashMap<u32, AppWindow>);
        let is_app_window = IsWindowVisible(window).as_bool()
            && GetWindowTextLengthW(window) > 0
            && GetWindow(window, GW_OWNER).is_err()
            && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0;
        if is_app_window {
            let kind = match is_cloaked(window) {
                true => AppWindow::Hidden,
                false => AppWindow::Open,
            };
            // On screen, a Store app's window is inside one that Windows owns.
            let store_app = w!("Windows.UI.Core.CoreWindow");
            let inner = FindWindowExW(Some(window), None, store_app, PCWSTR::null()).ok();
            for window in inner.into_iter().chain([window]) {
                let mut pid = 0;
                GetWindowThreadProcessId(window, Some(&mut pid));
                let best = found.entry(pid).or_insert(kind);
                *best = kind.max(*best);
            }
        }
        BOOL(1)
    }

    let mut found = HashMap::new();
    // SAFETY: `collect` runs only during this call, while `found` is alive.
    unsafe {
        let _ = EnumWindows(
            Some(collect),
            LPARAM(&mut found as *mut HashMap<u32, AppWindow> as isize),
        );
    }
    found
}

/// The running apps. An app with several processes can be listed several times.
#[cfg(target_os = "windows")]
pub fn running_programs(catalog: &AppCatalog) -> Vec<FoundApp> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        // The path tells browsers with a shared name apart.
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let windows = app_windows();

    system
        .processes()
        .iter()
        .filter_map(|(pid, process)| {
            let name = process.name().to_string_lossy();
            let path = process.exe().map(|path| path.to_string_lossy());
            let window = windows
                .get(&pid.as_u32())
                .copied()
                .unwrap_or(AppWindow::None);
            is_windows_app(&name, path.as_deref(), window, catalog)
                .then(|| FoundApp::new(&name, path.as_deref(), None, catalog))
        })
        .collect()
}

/// Other systems are not supported yet.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn running_programs(_catalog: &AppCatalog) -> Vec<FoundApp> {
    Vec::new()
}

/// Linux: the current user's processes that have an executable (kernel
/// threads have none), named by executable file name, without desktop daemons
/// and background work.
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
        let is_background = catalog.find_app(&name).is_none()
            && std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
                .is_ok_and(|cgroup| is_background_cgroup(&cgroup));
        if is_background {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog::tests::catalog;

    const HELPER: Option<&str> = Some(r"C:\Program Files\Vendor\helper.exe");

    fn is_app(name: &str, exe_path: Option<&str>, window: AppWindow) -> bool {
        is_windows_app(name, exe_path, window, &catalog())
    }

    #[test]
    fn a_program_without_a_window_is_not_an_app() {
        assert!(!is_app("helper.exe", HELPER, AppWindow::None));
        assert!(!is_app("service.exe", None, AppWindow::None));
    }

    #[test]
    fn an_app_the_catalog_knows_needs_no_window() {
        let firefox = Some(r"C:\Program Files\Mozilla Firefox\firefox.exe");
        assert!(is_app("Firefox.exe", firefox, AppWindow::None));
        assert!(is_app("firefox.exe", None, AppWindow::None));
        let in_windows = Some(r"C:\Windows\excel.exe");
        assert!(is_app("excel.exe", in_windows, AppWindow::None));
    }

    #[test]
    fn a_program_with_a_window_is_an_app() {
        for window in [AppWindow::Hidden, AppWindow::Open] {
            assert!(is_app("MyTool.exe", Some(r"D:\Tools\MyTool.exe"), window));
            // Store apps are not in the Windows folder.
            let store_app = Some(r"C:\Program Files\WindowsApps\Vendor.Tool_1.0\Tool.exe");
            assert!(is_app("tool.exe", store_app, window));
        }
        // The path of a program with more rights cannot be read.
        assert!(is_app("mytool.exe", None, AppWindow::Open));
    }

    /// Without a rule it is shown on Discord, so it must be possible to add one.
    #[test]
    fn a_program_of_windows_is_an_app_while_its_window_is_open() {
        for path in [
            r"C:\Windows\explorer.exe",
            r"c:\WINDOWS\System32\mstsc.exe",
            r"\\?\C:\Windows\System32\mmc.exe",
        ] {
            assert!(is_app("part.exe", Some(path), AppWindow::Open), "{path}");
            assert!(!is_app("part.exe", Some(path), AppWindow::Hidden), "{path}");
            assert!(!is_app("part.exe", Some(path), AppWindow::None), "{path}");
        }
    }

    #[test]
    fn the_host_of_store_apps_is_not_an_app() {
        let path = Some(r"C:\Windows\System32\ApplicationFrameHost.exe");
        assert!(!is_app("ApplicationFrameHost.exe", path, AppWindow::Open));
    }

    #[test]
    fn this_app_is_not_listed() {
        assert!(!is_app("better-rich-presence.exe", None, AppWindow::Open));
    }

    const USER: &str = "0::/user.slice/user-1000.slice/user@1000.service";

    #[test]
    fn parts_of_the_desktop_and_background_work_are_recognized() {
        for unit in [
            "session.slice/pipewire.service",
            "session.slice/vendor-daemon.service",
            "background.slice/indexer.service",
            "session.slice/session-vendor.slice/vendor-daemon.service",
        ] {
            assert!(is_background_cgroup(&format!("{USER}/{unit}\n")), "{unit}");
        }
        // systemd next to cgroup version 1.
        let hybrid = "4:memory:/user.slice\n1:name=systemd:/user.slice/user-1000.slice/user@1000.service/session.slice/a.service\n";
        assert!(is_background_cgroup(hybrid));
    }

    #[test]
    fn an_app_started_by_a_part_of_the_desktop_is_not_background() {
        for unit in [
            // A terminal puts what it starts into its own slice.
            "session.slice/vte-spawn-1b2c.scope",
            "background.slice/vte-spawn-1b2c.scope",
            "session.slice/dbus.service",
            "session.slice/dbus-broker.service",
            "session.slice/xdg-desktop-portal.service",
            "background.slice/plasma-dolphin.service",
            "session.slice/wayland-wm@example.desktop.service",
            "session.slice/org.gnome.Shell@wayland.service",
            "session.slice/plasma-plasmashell.service",
            "session.slice/plasma-kwin_wayland.service",
        ] {
            let cgroup = format!("{USER}/{unit}\n");
            assert!(!is_background_cgroup(&cgroup), "{unit}");
        }
    }

    #[test]
    fn a_program_in_any_other_place_is_not_background() {
        for unit in [
            "app.slice/app-gnome-org.example.App-12345.scope",
            "app.slice/app-flatpak-org.example.App-12345.scope",
            "app.slice/snap.example.app-1b2c.scope",
            "app.slice/dbus-:1.2-org.example.App@0.service",
            "app.slice/app-org.example.session.slice.App-1.scope",
        ] {
            assert!(!is_background_cgroup(&format!("{USER}/{unit}\n")), "{unit}");
        }
        for text in [
            "0::/user.slice/user-1000.slice/session-2.scope\n",
            "0::/\n",
            "",
        ] {
            assert!(!is_background_cgroup(text), "{text}");
        }
    }

    #[cfg(target_os = "linux")]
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

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_process_list_has_no_kernel_threads() {
        let processes = running_programs(&crate::infrastructure::catalog::load_catalog());
        assert!(processes
            .iter()
            .all(|p| !p.process_name.starts_with("kworker")));
        assert!(processes.iter().all(|p| !p.process_name.contains('/')));
    }
}
