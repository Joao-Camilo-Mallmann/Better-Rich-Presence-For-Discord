//! # Linux Activity Detection
//!
//! Detects the focused window, running rule apps and idle time on Linux,
//! across X11 and Wayland desktops.
//!
//! Layers:
//! - [`parsers`]: pure parsers for tool output (unit-tested with captured samples).
//! - [`backends`]: adapters that run desktop tools (`busctl`, `xprop`, `hyprctl`, …).
//! - [`process`]: `/proc` process identity and the rule-driven process scan.
//! - [`LinuxDetector`]: picks backends for the session, falls back to the
//!   process scan, and publishes the detection status.

pub mod backends;
pub mod parsers;
pub mod process;

use crate::application::watcher::{Activity, ActivitySource};
use crate::domain::app_name::is_own_process;
use crate::domain::browser::is_browser_process;
use crate::domain::catalog::AppCatalog;
use crate::domain::games::GameProcess;
use crate::domain::priority::{select_priority_program, RunningProcess, SelectedProgram};
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::window_presence::WindowSnapshot;
use crate::infrastructure::detection_status::{self, DetectionStatus};
use backends::{BackendUnavailable, IdleBackend, WindowBackend};
use log::info;
use parsers::WindowInfo;
use process::ProcessScanner;
use std::sync::Arc;

/// Re-detect backends every 30 ticks (60 s at the 2 s watcher interval)
/// while detection is degraded.
const REDETECT_EVERY_TICKS: u32 = 30;
/// Re-detect after this many consecutive "unavailable" answers.
const MAX_UNAVAILABLE_STREAK: u32 = 3;
/// Window backend label used when only the process scan is available.
pub const PROCESS_SCAN_LABEL: &str = "process-scan";

/// Desktop session facts that decide which backends to try.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionEnv {
    pub wayland: bool,
    pub x11: bool,
    pub gnome: bool,
    pub hyprland: bool,
    pub sway: bool,
}

impl SessionEnv {
    /// Builds the session facts from an environment lookup (testable).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let var = |key: &str| get(key).filter(|v| !v.trim().is_empty());
        let session_type = var("XDG_SESSION_TYPE").unwrap_or_default().to_lowercase();
        let wayland = session_type == "wayland"
            || (session_type != "x11" && var("WAYLAND_DISPLAY").is_some());
        let x11 = !wayland && (session_type == "x11" || var("DISPLAY").is_some());
        let desktop = var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_lowercase();
        Self {
            wayland,
            x11,
            gnome: desktop.contains("gnome"),
            hyprland: var("HYPRLAND_INSTANCE_SIGNATURE").is_some(),
            sway: var("SWAYSOCK").is_some(),
        }
    }

    /// Reads the session facts from the process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}

/// Focused-window backends to try, in order. X11 hints are never used on
/// Wayland: they only describe XWayland windows and go stale.
pub fn window_candidates(env: &SessionEnv) -> Vec<WindowBackend> {
    let mut candidates = Vec::new();
    if env.hyprland {
        candidates.push(WindowBackend::Hyprland);
    }
    if env.sway {
        candidates.push(WindowBackend::Sway);
    }
    if env.wayland && env.gnome {
        // Focused Window D-Bus answers in one call; current Window Calls
        // versions need `List` plus one `Details` call per window.
        candidates.push(WindowBackend::GnomeFocusedWindow);
        candidates.push(WindowBackend::GnomeWindowCalls);
    }
    if env.x11 {
        candidates.push(WindowBackend::X11);
    }
    candidates
}

/// Idle backends to try, in order.
pub fn idle_candidates(env: &SessionEnv) -> Vec<IdleBackend> {
    let mut candidates = Vec::new();
    if env.gnome {
        candidates.push(IdleBackend::GnomeMutter);
    }
    if env.x11 {
        candidates.push(IdleBackend::XPrintIdle);
    }
    candidates
}

/// User-facing hint for degraded detection, `None` when detection is complete.
pub fn detection_hint(
    env: &SessionEnv,
    window: Option<WindowBackend>,
    idle: Option<IdleBackend>,
    tool_available: impl Fn(&str) -> bool,
) -> Option<String> {
    const RULES_ONLY: &str =
        "Until then, only apps from your rules are detected while they are running.";
    let mut parts: Vec<String> = Vec::new();

    if window.is_none() {
        if env.wayland && env.gnome && !tool_available("busctl") {
            parts.push(format!(
                "Focused-window detection on GNOME needs busctl (systemd). {}",
                RULES_ONLY
            ));
        } else if env.wayland && env.gnome {
            parts.push(format!(
                "Install and enable the \"Focused Window D-Bus\" GNOME Shell extension \
                 (extensions.gnome.org/extension/5592/focused-window-d-bus) to detect the focused window. {}",
                RULES_ONLY
            ));
        } else if env.x11 && !tool_available("xprop") {
            parts.push(format!(
                "Install xprop (package x11-utils) to detect the focused window. {}",
                RULES_ONLY
            ));
        } else {
            parts.push(
                "Focused-window detection is not supported on this desktop yet. \
                 Only apps from your rules are detected while they are running."
                    .to_string(),
            );
        }
    }

    if idle.is_none() {
        if env.x11 {
            parts.push("Install xprintidle to enable idle detection.".to_string());
        } else {
            parts.push("Idle detection is not available on this desktop.".to_string());
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

/// What a backend window turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
enum WindowIdentity {
    /// Another application's window.
    App(DetectedWindow),
    /// One of this app's own windows, which is never reported.
    Own,
    /// Neither a process nor a window class to name it by.
    Unknown,
}

/// Resolves a backend window to an app identity.
fn identify_window(window: WindowInfo, self_pid: u32) -> WindowIdentity {
    if window.pid == Some(self_pid) {
        return WindowIdentity::Own;
    }
    let Some(primary) = window
        .pid
        .and_then(process::process_name)
        .or_else(|| (!window.class.is_empty()).then(|| window.class.clone()))
    else {
        return WindowIdentity::Unknown;
    };
    if is_own_process(&primary) {
        return WindowIdentity::Own;
    }
    let comm = window.pid.and_then(process::comm_name);
    let exe_path = window.pid.and_then(process::exe_path);
    let aliases = process::build_aliases(&primary, &window.class, comm.as_deref());
    WindowIdentity::App(DetectedWindow {
        process_name: primary,
        exe_path,
        aliases,
        title: window.title,
        pid: window.pid,
    })
}

/// A window resolved to an app identity, ready for the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedWindow {
    pub process_name: String,
    pub exe_path: Option<String>,
    pub aliases: Vec<String>,
    pub title: String,
    pub pid: Option<u32>,
}

/// Stateful Linux detector owned by the watcher task.
pub struct LinuxDetector {
    catalog: Arc<AppCatalog>,
    env: SessionEnv,
    window_backend: Option<WindowBackend>,
    idle_backend: Option<IdleBackend>,
    unavailable_streak: u32,
    ticks_since_detect: u32,
    detected_once: bool,
    scanner: ProcessScanner,
    self_pid: u32,
    /// Whether this tick's focused window was one of our own.
    own_window_focused: bool,
}

impl LinuxDetector {
    /// Creates the detector and runs the first backend detection.
    pub fn new(catalog: Arc<AppCatalog>) -> Self {
        let mut detector = Self {
            catalog,
            env: SessionEnv::from_env(),
            window_backend: None,
            idle_backend: None,
            unavailable_streak: 0,
            ticks_since_detect: 0,
            detected_once: false,
            scanner: ProcessScanner::default(),
            self_pid: std::process::id(),
            own_window_focused: false,
        };
        detector.detect();
        detector
    }

    /// Probes the candidate backends and publishes the detection status.
    fn detect(&mut self) {
        let previous = (self.window_backend, self.idle_backend);
        self.window_backend = window_candidates(&self.env)
            .into_iter()
            .find(|backend| backend.focused().is_ok());
        self.idle_backend = idle_candidates(&self.env)
            .into_iter()
            .find(|backend| backend.idle_ms().is_ok());
        self.unavailable_streak = 0;
        self.ticks_since_detect = 0;

        let window_label = self
            .window_backend
            .map(WindowBackend::label)
            .unwrap_or(PROCESS_SCAN_LABEL);
        let idle_label = self.idle_backend.map(IdleBackend::label);

        if !self.detected_once || previous != (self.window_backend, self.idle_backend) {
            info!(
                "Detection backends: window={}, idle={} ({:?})",
                window_label,
                idle_label.unwrap_or("none"),
                self.env
            );
            self.detected_once = true;
        }

        detection_status::set(DetectionStatus {
            window_backend: Some(window_label.to_string()),
            idle_backend: idle_label.map(str::to_string),
            hint: detection_hint(
                &self.env,
                self.window_backend,
                self.idle_backend,
                backends::command_available,
            ),
        });
    }

    /// Call once per watcher tick; re-detects backends when needed.
    fn tick(&mut self) {
        self.own_window_focused = false;
        self.ticks_since_detect = self.ticks_since_detect.saturating_add(1);
        let degraded = self.window_backend.is_none() || self.idle_backend.is_none();
        if self.unavailable_streak >= MAX_UNAVAILABLE_STREAK
            || (degraded && self.ticks_since_detect >= REDETECT_EVERY_TICKS)
        {
            self.detect();
        }
    }

    /// Milliseconds since the last user input (0 when unknown).
    fn idle_ms(&self) -> u64 {
        self.idle_backend
            .and_then(|backend| backend.idle_ms().ok())
            .unwrap_or(0)
    }

    /// Focused window from the active backend (no fallback).
    fn backend_foreground(&mut self) -> Option<DetectedWindow> {
        self.own_window_focused = false;
        let backend = self.window_backend?;
        match backend.focused() {
            Ok(window) => {
                self.unavailable_streak = 0;
                match window.map(|w| identify_window(w, self.self_pid)) {
                    Some(WindowIdentity::App(detected)) => Some(detected),
                    Some(WindowIdentity::Own) => {
                        self.own_window_focused = true;
                        None
                    }
                    Some(WindowIdentity::Unknown) | None => None,
                }
            }
            Err(BackendUnavailable) => {
                self.unavailable_streak += 1;
                None
            }
        }
    }

    /// Processes that may be shown. Reading a path costs a system call, so only
    /// browsers, which need it to tell forks apart, get one.
    fn running_processes(&mut self) -> Vec<RunningProcess> {
        let self_pid = self.self_pid;
        self.scanner
            .scan()
            .into_iter()
            .filter(|(pid, _)| *pid != self_pid)
            .map(|(pid, process_name)| RunningProcess {
                pid,
                exe_path: is_browser_process(&process_name)
                    .then(|| process::exe_path(pid))
                    .flatten(),
                aliases: process::build_aliases(&process_name, "", None),
                process_name,
            })
            .collect()
    }

    /// Title of a window that belongs to the selected program, if the backend can
    /// list windows. Windows of its own processes come first.
    fn title_for_app(
        &self,
        backend: WindowBackend,
        selected: &SelectedProgram,
        running: &[RunningProcess],
    ) -> Option<String> {
        let mut windows = backend.windows();
        let index = windows
            .iter()
            .position(|w| w.pid.is_some_and(|pid| selected.pids.contains(&pid)))
            .or_else(|| {
                windows
                    .iter()
                    .position(|w| selected.owns_window(w.pid, &[&w.class], running))
            })?;
        let mut window = windows.swap_remove(index);
        backend.complete_title(&mut window);
        (!window.title.is_empty()).then_some(window.title)
    }

    /// Whether a process is a game that Discord shows by itself.
    fn is_game(&self, process_name: &str, exe_path: Option<&str>, pid: u32) -> bool {
        let arguments = || process::arguments(pid);
        if process::is_wine(process_name) {
            if let Some(program) = process::windows_program(&arguments()) {
                return self.catalog.is_game(&program, Some(&program), arguments);
            }
        }
        let path = exe_path
            .map(str::to_string)
            .or_else(|| process::exe_path(pid));
        self.catalog
            .is_game(process_name, path.as_deref(), arguments)
    }

    /// The focused window, and whether it is a game. A game that is left to Discord
    /// is not a window.
    fn foreground(&mut self, settings: &Settings) -> (Option<DetectedWindow>, Option<GameProcess>) {
        let window = self.backend_foreground();
        let game = window.as_ref().and_then(|window| {
            let pid = window.pid?;
            let path = window.exe_path.as_deref();
            self.is_game(&window.process_name, path, pid)
                .then(|| GameProcess {
                    pid,
                    started_at: process::proc_starttime(pid).unwrap_or(0),
                })
        });
        let is_left_out = settings.let_discord_show_games && game.is_some();
        (window.filter(|_| !is_left_out), game)
    }

    /// Normal mode without a focused-window backend: the running app highest in
    /// the list.
    fn scanned_window(&mut self, rules: &[AppRule], settings: &Settings) -> Option<DetectedWindow> {
        if !rules.iter().any(|r| r.enabled) {
            return None;
        }
        let running = self.running_processes();
        let is_game = |process: &RunningProcess| {
            settings.let_discord_show_games
                && self.is_game(&process.process_name, None, process.pid)
        };
        let selected = select_priority_program(&running, None, rules, &self.catalog, is_game)?;
        let pid = selected.pids.first().copied();
        Some(DetectedWindow {
            title: selected.process_name.clone(),
            exe_path: pid.and_then(process::exe_path),
            process_name: selected.process_name,
            aliases: selected.aliases,
            pid,
        })
    }

    /// Max Priority Mode: the highest-priority running rule app, flagged as
    /// prioritized (with the foreground app) when another app has focus.
    fn priority_window(
        &mut self,
        rules: &[AppRule],
        settings: &Settings,
        foreground: Option<DetectedWindow>,
    ) -> Option<(DetectedWindow, bool, Option<String>)> {
        if !rules.iter().any(|r| r.enabled) {
            return foreground.map(|f| (f, false, None));
        }
        let running = self.running_processes();
        let focused_pid = foreground.as_ref().and_then(|f| f.pid);
        let is_game = |process: &RunningProcess| {
            settings.let_discord_show_games
                && self.is_game(&process.process_name, None, process.pid)
        };
        let Some(selected) =
            select_priority_program(&running, focused_pid, rules, &self.catalog, is_game)
        else {
            return foreground.map(|f| (f, false, None));
        };

        if let Some(fg) = &foreground {
            let names: Vec<&str> = std::iter::once(&fg.process_name)
                .chain(&fg.aliases)
                .map(String::as_str)
                .collect();
            if selected.owns_window(fg.pid, &names, &running) {
                return foreground.map(|f| (f, false, None));
            }
        }

        let title = self
            .window_backend
            .and_then(|backend| self.title_for_app(backend, &selected, &running))
            .unwrap_or_else(|| selected.process_name.clone());
        let foreground_app = foreground.map(|f| f.process_name);
        let is_prioritized = foreground_app.is_some();
        let pid = selected.pids.first().copied();

        Some((
            DetectedWindow {
                process_name: selected.process_name,
                exe_path: pid.and_then(process::exe_path),
                aliases: selected.aliases,
                title,
                pid,
            },
            is_prioritized,
            foreground_app,
        ))
    }
}

impl ActivitySource for LinuxDetector {
    fn poll(&mut self, rules: &[AppRule], settings: &Settings) -> Activity {
        self.tick();
        let idle_ms = self.idle_ms();
        let (foreground, game) = self.foreground(settings);
        let window = if settings.priority_mode_enabled {
            self.priority_window(rules, settings, foreground)
        } else if self.window_backend.is_some() {
            foreground.map(|w| (w, false, None))
        } else {
            self.scanned_window(rules, settings)
                .map(|w| (w, false, None))
        };
        Activity {
            window: window.map(|(w, is_prioritized, foreground_app)| WindowSnapshot {
                process_name: w.process_name,
                exe_path: w.exe_path,
                aliases: w.aliases,
                window_title: w.title,
                is_prioritized,
                foreground_app,
            }),
            game,
            idle_ms,
            own_window_focused: self.own_window_focused,
        }
    }

    fn is_running(&mut self, game: GameProcess) -> bool {
        process::proc_starttime(game.pid) == Some(game.started_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_from(vars: &[(&str, &str)]) -> SessionEnv {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        SessionEnv::from_lookup(|key| map.get(key).cloned())
    }

    fn gnome_wayland() -> SessionEnv {
        env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
            ("WAYLAND_DISPLAY", "wayland-0"),
            ("DISPLAY", ":0"),
        ])
    }

    #[test]
    fn gnome_wayland_uses_extensions_and_never_x11() {
        let env = gnome_wayland();
        assert!(env.wayland && env.gnome && !env.x11);
        assert_eq!(
            window_candidates(&env),
            vec![
                WindowBackend::GnomeFocusedWindow,
                WindowBackend::GnomeWindowCalls
            ]
        );
        assert_eq!(idle_candidates(&env), vec![IdleBackend::GnomeMutter]);
    }

    #[test]
    fn x11_session_uses_xprop() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("XDG_CURRENT_DESKTOP", "XFCE"),
            ("DISPLAY", ":0"),
        ]);
        assert_eq!(window_candidates(&env), vec![WindowBackend::X11]);
        assert_eq!(idle_candidates(&env), vec![IdleBackend::XPrintIdle]);

        let gnome_x11 = env_from(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("XDG_CURRENT_DESKTOP", "GNOME"),
            ("DISPLAY", ":0"),
        ]);
        assert_eq!(window_candidates(&gnome_x11), vec![WindowBackend::X11]);
        assert_eq!(
            idle_candidates(&gnome_x11),
            vec![IdleBackend::GnomeMutter, IdleBackend::XPrintIdle]
        );
    }

    #[test]
    fn display_without_session_type_counts_as_x11() {
        let env = env_from(&[("DISPLAY", ":0")]);
        assert!(env.x11 && !env.wayland);
    }

    #[test]
    fn wlroots_compositors() {
        let hyprland = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("DISPLAY", ":1"),
            ("HYPRLAND_INSTANCE_SIGNATURE", "abc"),
        ]);
        assert_eq!(window_candidates(&hyprland), vec![WindowBackend::Hyprland]);
        assert!(idle_candidates(&hyprland).is_empty());

        let sway = env_from(&[
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("SWAYSOCK", "/run/user/1000/sway.sock"),
        ]);
        assert_eq!(window_candidates(&sway), vec![WindowBackend::Sway]);
    }

    #[test]
    fn kde_wayland_has_no_window_backend() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "KDE"),
            ("WAYLAND_DISPLAY", "wayland-0"),
        ]);
        assert!(window_candidates(&env).is_empty());
    }

    #[test]
    fn hint_for_gnome_wayland_without_extension() {
        let hint = detection_hint(
            &gnome_wayland(),
            None,
            Some(IdleBackend::GnomeMutter),
            |_| true,
        )
        .unwrap();
        assert!(hint.contains("Focused Window D-Bus"));
        assert!(hint.contains("extension/5592"));
        assert!(hint.contains("only apps from your rules"));
    }

    #[test]
    fn no_hint_when_detection_is_complete() {
        assert_eq!(
            detection_hint(
                &gnome_wayland(),
                Some(WindowBackend::GnomeFocusedWindow),
                Some(IdleBackend::GnomeMutter),
                |_| true
            ),
            None
        );
    }

    #[test]
    fn hint_for_unsupported_wayland_desktop() {
        let env = env_from(&[
            ("XDG_SESSION_TYPE", "wayland"),
            ("XDG_CURRENT_DESKTOP", "KDE"),
        ]);
        let hint = detection_hint(&env, None, None, |_| true).unwrap();
        assert!(hint.contains("not supported on this desktop"));
        assert!(hint.contains("Idle detection is not available"));
    }

    #[test]
    fn hint_for_x11_missing_tools() {
        let env = env_from(&[("XDG_SESSION_TYPE", "x11"), ("DISPLAY", ":0")]);
        let hint = detection_hint(&env, None, None, |tool| tool != "xprop").unwrap();
        assert!(hint.contains("x11-utils"));
        assert!(hint.contains("xprintidle"));
    }

    #[test]
    fn identify_window_own_pid_is_own() {
        let window = WindowInfo {
            pid: Some(4242),
            title: "Better Rich Presence".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Own);
    }

    #[test]
    fn identify_window_own_name_without_pid_is_own() {
        let window = WindowInfo {
            class: "better-rich-presence".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Own);
    }

    #[test]
    fn identify_window_without_pid_or_class_is_unknown() {
        let window = WindowInfo {
            title: "Untitled".to_string(),
            ..Default::default()
        };
        assert_eq!(identify_window(window, 4242), WindowIdentity::Unknown);
    }

    #[test]
    fn identify_window_names_other_apps_by_class() {
        let window = WindowInfo {
            class: "code".to_string(),
            title: "main.rs - project - Visual Studio Code".to_string(),
            ..Default::default()
        };
        match identify_window(window, 4242) {
            WindowIdentity::App(detected) => {
                assert_eq!(detected.process_name, "code");
                assert_eq!(detected.title, "main.rs - project - Visual Studio Code");
                assert_eq!(detected.pid, None);
            }
            other => panic!("expected an app window, got {other:?}"),
        }
    }

    #[test]
    fn self_names_are_recognized() {
        assert!(is_own_process("better-rich-presence"));
        assert!(is_own_process("Better_Rich_Presence.exe"));
        assert!(!is_own_process("code"));
    }
}
