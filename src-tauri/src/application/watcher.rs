//! Watches which window is current and how long the user has been idle, and
//! tells the engine when either changes.

use std::time::Duration;

use log::debug;
use tokio::sync::mpsc::Sender;

use crate::application::events::EngineEvent;
use crate::application::state::AppState;
use crate::domain::rule::AppRule;
use crate::domain::text::truncate_for_log;
use crate::domain::window_focus::keeps_last_window;
use crate::domain::window_presence::WindowSnapshot;

const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// What a detection poll found.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    /// The window to show, or `None` when no app has one.
    pub window: Option<WindowSnapshot>,
    /// Milliseconds since the last input, `0` when unknown.
    pub idle_ms: u64,
    /// Whether one of this app's own windows has focus.
    pub own_window_focused: bool,
}

/// Detects the current window and idle time on one operating system.
pub trait ActivitySource: Send {
    /// `priority_mode` asks for the running app highest in `rules` instead of
    /// the focused one.
    fn poll(&mut self, rules: &[AppRule], priority_mode: bool) -> Activity;
}

/// Turns polls into events: only changes are reported.
#[derive(Debug, Default)]
pub struct WindowWatcher {
    last_window: Option<WindowSnapshot>,
    /// `Some(minutes)` while idle, so every new idle minute is reported.
    last_idle_minutes: Option<u32>,
    keeping_last_window: bool,
}

impl WindowWatcher {
    pub fn observe(&mut self, activity: Activity) -> Vec<EngineEvent> {
        let mut events = Vec::new();

        let idle_minutes = u32::try_from(activity.idle_ms / 60_000).unwrap_or(u32::MAX);
        let idle = (idle_minutes > 0).then_some(idle_minutes);
        if idle != self.last_idle_minutes {
            events.push(EngineEvent::IdleChanged {
                idle: idle.is_some(),
                idle_minutes,
            });
            self.last_idle_minutes = idle;
        }

        // Our own window is hidden from detection. While it has focus the last
        // reported app is kept, so opening this app does not clear the presence.
        let last_process = self.last_window.as_ref().map_or("", |w| &w.process_name);
        let keep = keeps_last_window(
            activity.own_window_focused,
            last_process,
            activity.window.as_ref().map(|w| w.process_name.as_str()),
        );
        if keep && !self.keeping_last_window {
            debug!("Own window focused — keeping {last_process}");
        }
        self.keeping_last_window = keep;
        if keep {
            return events;
        }

        match activity.window {
            Some(window) => {
                let changed = self.last_window.as_ref().is_none_or(|last| {
                    last.process_name != window.process_name
                        || last.exe_path != window.exe_path
                        || last.window_title != window.window_title
                });
                if changed {
                    log_window(&window);
                    self.last_window = Some(window.clone());
                    events.push(EngineEvent::WindowChanged(window));
                }
            }
            None => {
                if self.last_window.take().is_some() {
                    debug!("No active window detected");
                    events.push(EngineEvent::WindowChanged(WindowSnapshot::default()));
                }
            }
        }
        events
    }
}

fn log_window(window: &WindowSnapshot) {
    let name = &window.process_name;
    let title = truncate_for_log(&window.window_title, 80);
    match (&window.foreground_app, window.is_prioritized) {
        (Some(focused), true) => {
            debug!("Window changed: {name} (priority over {focused}) — \"{title}\"");
        }
        (None, true) => debug!("Window changed: {name} (prioritized) — \"{title}\""),
        _ => debug!("Window changed: {name} — \"{title}\""),
    }
}

/// Polls `source` for as long as the app runs.
pub async fn watch(mut source: impl ActivitySource, state: AppState, engine: Sender<EngineEvent>) {
    let mut watcher = WindowWatcher::default();
    let mut ticker = tokio::time::interval(POLL_INTERVAL);
    loop {
        ticker.tick().await;
        let activity = source.poll(&state.rules(), state.settings().priority_mode_enabled);
        for event in watcher.observe(activity) {
            let _ = engine.send(event).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(process_name: &str, title: &str) -> Option<WindowSnapshot> {
        Some(WindowSnapshot {
            process_name: process_name.to_string(),
            window_title: title.to_string(),
            ..Default::default()
        })
    }

    /// The process names reported for a poll with this window.
    fn reported(watcher: &mut WindowWatcher, window: Option<WindowSnapshot>) -> Vec<String> {
        observe(
            watcher,
            Activity {
                window,
                ..Default::default()
            },
        )
    }

    fn observe(watcher: &mut WindowWatcher, activity: Activity) -> Vec<String> {
        watcher
            .observe(activity)
            .into_iter()
            .map(|event| match event {
                EngineEvent::WindowChanged(w) => format!("window:{}", w.process_name),
                EngineEvent::IdleChanged { idle, idle_minutes } => {
                    format!("idle:{idle}:{idle_minutes}")
                }
                other => panic!("unexpected {other:?}"),
            })
            .collect()
    }

    #[test]
    fn only_changes_are_reported() {
        let mut watcher = WindowWatcher::default();
        assert_eq!(reported(&mut watcher, window("code", "a")), ["window:code"]);
        assert!(reported(&mut watcher, window("code", "a")).is_empty());
        assert_eq!(reported(&mut watcher, window("code", "b")), ["window:code"]);
        assert_eq!(reported(&mut watcher, window("gimp", "b")), ["window:gimp"]);
    }

    #[test]
    fn a_missing_window_is_reported_once() {
        let mut watcher = WindowWatcher::default();
        assert!(reported(&mut watcher, None).is_empty());
        reported(&mut watcher, window("code", "a"));
        assert_eq!(reported(&mut watcher, None), ["window:"]);
        assert!(reported(&mut watcher, None).is_empty());
        assert_eq!(reported(&mut watcher, window("code", "a")), ["window:code"]);
    }

    #[test]
    fn our_own_window_keeps_the_last_app() {
        let mut watcher = WindowWatcher::default();
        reported(&mut watcher, window("code", "a"));
        let own = Activity {
            own_window_focused: true,
            ..Default::default()
        };
        assert!(observe(&mut watcher, own.clone()).is_empty());
        assert!(reported(&mut watcher, window("code", "a")).is_empty());

        // Before any app was seen there is nothing to keep.
        assert!(observe(&mut WindowWatcher::default(), own).is_empty());
    }

    #[test]
    fn every_idle_minute_and_the_return_are_reported() {
        let mut watcher = WindowWatcher::default();
        let mut idle = |ms| {
            observe(
                &mut watcher,
                Activity {
                    idle_ms: ms,
                    ..Default::default()
                },
            )
        };
        assert!(idle(59_999).is_empty());
        assert_eq!(idle(60_000), ["idle:true:1"]);
        assert!(idle(90_000).is_empty());
        assert_eq!(idle(120_000), ["idle:true:2"]);
        assert_eq!(idle(0), ["idle:false:0"]);
        assert!(idle(0).is_empty());
    }
}
