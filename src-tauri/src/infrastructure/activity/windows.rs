//! Windows activity detection.

use std::sync::Arc;

use crate::application::watcher::{Activity, ActivitySource};
use crate::domain::app_name::is_own_process;
use crate::domain::catalog::AppCatalog;
use crate::domain::games::GameProcess;
use crate::domain::priority::{select_priority_program, RunningProcess};
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::window_presence::WindowSnapshot;
use crate::infrastructure::detection_status::{self, DetectionStatus};
use ::windows::core::{w, PCWSTR};
use ::windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use ::windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use ::windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible,
};
use sysinfo::System;

fn get_idle_time_ms() -> u32 {
    let mut last_input = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };

    unsafe {
        if GetLastInputInfo(&mut last_input).as_bool() {
            let tick_count = ::windows::Win32::System::SystemInformation::GetTickCount();
            return tick_count.saturating_sub(last_input.dwTime);
        }
    }
    0
}

/// Whether the foreground window belongs to this process.
fn own_window_focused() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return false;
        }

        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        pid != 0 && pid == std::process::id()
    }
}

/// The focused window of another app.
struct ForegroundWindow {
    pid: u32,
    started_at: u64,
    process_name: String,
    exe_path: Option<String>,
    title: String,
}

fn get_foreground_window_info(sys: &mut System) -> Option<ForegroundWindow> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }

        // A Store app's window is inside one that Windows owns, for every such app.
        let store_app = w!("Windows.UI.Core.CoreWindow");
        let owner = FindWindowExW(Some(hwnd), None, store_app, PCWSTR::null()).unwrap_or(hwnd);
        let mut pid = 0;
        GetWindowThreadProcessId(owner, Some(&mut pid));

        if pid == 0 || pid == std::process::id() {
            return None;
        }

        let mut title_buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut title_buf);
        let window_title = String::from_utf16_lossy(&title_buf[..len as usize]);

        // Refresh only the specific process to save CPU
        let pid_val = sysinfo::Pid::from_u32(pid);
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid_val]),
            true,
            // Not the launch arguments: they can hold personal data.
            sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
        );

        let proc_ref = sys.process(sysinfo::Pid::from_u32(pid));
        let started_at = proc_ref.map_or(0, |p| p.start_time());
        let exe_path = proc_ref
            .and_then(|p| p.exe())
            .map(|path| path.to_string_lossy().into_owned());
        let process_name = proc_ref
            .map(|p| p.name().to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("unknown_{}.exe", pid));

        // sysinfo often returns uppercase for some process names, standardize it to lowercase for matching
        let process_name = process_name.to_lowercase();

        if is_own_process(&process_name) {
            return None;
        }

        Some(ForegroundWindow {
            pid,
            started_at,
            process_name,
            exe_path,
            title: window_title,
        })
    }
}

struct EnumData<'a> {
    target_pids: &'a [u32],
    found_title: Option<String>,
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let data = &mut *(lparam.0 as *mut EnumData<'_>);

    if IsWindowVisible(hwnd).as_bool() {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));

        if data.target_pids.contains(&pid) {
            let mut title_buf = [0u16; 512];
            let len = GetWindowTextW(hwnd, &mut title_buf);
            if len > 0 {
                let title = String::from_utf16_lossy(&title_buf[..len as usize]);
                if !title.is_empty() {
                    data.found_title = Some(title);
                    return BOOL(0); // Stop enumerating
                }
            }
        }
    }
    BOOL(1) // Continue
}

/// What a process was started with. Never logged: it can hold personal data.
fn arguments(sys: &mut System, pid: u32) -> Vec<String> {
    let pid = sysinfo::Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::Some(&[pid]),
        true,
        sysinfo::ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::OnlyIfNotSet),
    );
    let Some(process) = sys.process(pid) else {
        return Vec::new();
    };
    let words = process.cmd().iter().map(|word| word.to_string_lossy());
    words.map(|word| word.into_owned()).collect()
}

/// Every process that may be shown, named like a rule names it.
fn running_processes(sys: &System) -> Vec<RunningProcess> {
    sys.processes()
        .iter()
        .filter_map(|(pid, process)| {
            let process_name = process.name().to_string_lossy().to_lowercase();
            if is_own_process(&process_name) {
                return None;
            }
            Some(RunningProcess {
                pid: pid.as_u32(),
                process_name,
                exe_path: process
                    .exe()
                    .map(|path| path.to_string_lossy().into_owned()),
                aliases: Vec::new(),
            })
        })
        .collect()
}

/// Title of the first visible window that belongs to one of `pids`.
fn window_title_of(pids: &[u32]) -> Option<String> {
    let mut data = EnumData {
        target_pids: pids,
        found_title: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_proc),
            LPARAM(&mut data as *mut EnumData<'_> as isize),
        );
    }
    data.found_title
}

impl From<ForegroundWindow> for WindowSnapshot {
    fn from(window: ForegroundWindow) -> Self {
        Self {
            process_name: window.process_name,
            exe_path: window.exe_path,
            window_title: window.title,
            ..Default::default()
        }
    }
}

/// Detection through Win32 and the process list.
pub struct WindowsActivity {
    system: System,
    catalog: Arc<AppCatalog>,
}

impl WindowsActivity {
    pub fn new(catalog: Arc<AppCatalog>) -> Self {
        detection_status::set(DetectionStatus {
            window_backend: Some("win32".to_string()),
            idle_backend: Some("win32".to_string()),
            hint: None,
        });
        Self {
            system: System::new(),
            catalog,
        }
    }

    /// The focused window, and whether it is a game. A game that is left to Discord
    /// is not a window.
    fn foreground(
        &mut self,
        settings: &Settings,
    ) -> (Option<ForegroundWindow>, Option<GameProcess>) {
        let window = get_foreground_window_info(&mut self.system);
        let game = window
            .as_ref()
            .filter(|window| {
                let arguments = || arguments(&mut self.system, window.pid);
                let path = window.exe_path.as_deref();
                self.catalog.is_game(&window.process_name, path, arguments)
            })
            .map(|window| GameProcess {
                pid: window.pid,
                started_at: window.started_at,
            });
        let is_left_out = settings.let_discord_show_games && game.is_some();
        (window.filter(|_| !is_left_out), game)
    }

    /// The running app highest in the list, wherever the focus is.
    fn priority_window(
        &mut self,
        rules: &[AppRule],
        settings: &Settings,
        foreground: Option<ForegroundWindow>,
    ) -> Option<WindowSnapshot> {
        self.system
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let running = running_processes(&self.system);

        let focused_pid = foreground.as_ref().map(|window| window.pid);
        let system = &mut self.system;
        let catalog = &self.catalog;
        let is_game = |process: &RunningProcess| {
            let arguments = || arguments(system, process.pid);
            let path = process.exe_path.as_deref();
            settings.let_discord_show_games
                && catalog.is_game(&process.process_name, path, arguments)
        };
        let Some(selected) =
            select_priority_program(&running, focused_pid, rules, catalog, is_game)
        else {
            // No running app has a rule: show the focused one.
            return foreground.map(WindowSnapshot::from);
        };

        let focused = foreground
            .as_ref()
            .filter(|window| selected.pids.contains(&window.pid));
        let window_title = focused
            .map(|window| window.title.clone())
            .filter(|title| !title.is_empty())
            .or_else(|| window_title_of(&selected.pids))
            .unwrap_or_else(|| selected.process_name.clone());
        // Shown although another app has focus.
        let foreground_app = match focused {
            Some(_) => None,
            None => foreground
                .as_ref()
                .map(|window| window.process_name.clone()),
        };

        Some(WindowSnapshot {
            process_name: selected.process_name,
            exe_path: selected.exe_path,
            aliases: Vec::new(),
            window_title,
            is_prioritized: foreground_app.is_some(),
            foreground_app,
        })
    }
}

impl ActivitySource for WindowsActivity {
    fn poll(&mut self, rules: &[AppRule], settings: &Settings) -> Activity {
        let idle_ms = u64::from(get_idle_time_ms());
        let (foreground, game) = self.foreground(settings);
        let window = if settings.priority_mode_enabled {
            self.priority_window(rules, settings, foreground)
        } else {
            foreground.map(WindowSnapshot::from)
        };
        Activity {
            window,
            game,
            idle_ms,
            own_window_focused: own_window_focused(),
        }
    }

    fn is_running(&mut self, game: GameProcess) -> bool {
        let pid = sysinfo::Pid::from_u32(game.pid);
        self.system.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid]),
            true,
            sysinfo::ProcessRefreshKind::nothing(),
        );
        self.system
            .process(pid)
            .is_some_and(|process| process.start_time() == game.started_at)
    }
}
