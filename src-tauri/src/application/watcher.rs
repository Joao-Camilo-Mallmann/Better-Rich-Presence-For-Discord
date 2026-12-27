//! Watches which window is current and how long the user has been idle, and
//! tells the engine when either changes.

use std::time::Duration;

use log::debug;
use tokio::sync::mpsc::Sender;
use tokio::time::MissedTickBehavior;

use crate::application::events::EngineEvent;
use crate::application::state::AppState;
use crate::domain::games::GameProcess;
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::text::truncate_for_log;
use crate::domain::window_focus::keeps_last_window;
use crate::domain::window_presence::WindowSnapshot;

const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// What a detection poll found.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    /// The window to show, or `None` when no app has one.
    pub window: Option<WindowSnapshot>,
    /// The focused program when it is a game. It is `window` too, unless games are
    /// left to Discord.
    pub game: Option<GameProcess>,
    /// Milliseconds since the last input, `0` when unknown.
    pub idle_ms: u64,
    /// Whether one of this app's own windows has focus.
    pub own_window_focused: bool,
}

/// Detects the current window and idle time on one operating system.
pub trait ActivitySource: Send {
    /// The focused window, or in Priority list mode the running app highest in
    /// `rules`.
    fn poll(&mut self, rules: &[AppRule], settings: &Settings) -> Activity;

    /// Whether a game seen in an earlier poll still runs.
    fn is_running(&mut self, game: GameProcess) -> bool;
}

/// Turns polls into events: only changes are reported.
#[derive(Debug, Default)]
pub struct WindowWatcher {
    last_window: Option<WindowSnapshot>,
    /// `Some(minutes)` while idle, so every new idle minute is reported.
    last_idle_minutes: Option<u32>,
    keeping_last_window: bool,
    /// The games that are played: they had focus and have not been closed. Known
    /// also while games are not left to Discord, so the setting works at once.
    games: Vec<GameProcess>,
    is_paused: bool,
}

impl WindowWatcher {
    /// `is_running` is asked about games that have lost focus.
    pub fn observe(
        &mut self,
        activity: Activity,
        leave_games_to_discord: bool,
        mut is_running: impl FnMut(GameProcess) -> bool,
    ) -> Vec<EngineEvent> {
        self.games
            .retain(|game| Some(*game) == activity.game || is_running(*game));
        if let Some(game) = activity.game.filter(|game| !self.games.contains(game)) {
            self.games.push(game);
        }
        let is_paused = leave_games_to_discord && !self.games.is_empty();
        let was_paused = std::mem::replace(&mut self.is_paused, is_paused);

        // The pause starts before anything else is reported and ends after it, so
        // nothing outdated is shown in between.
        let mut events = Vec::new();
        if is_paused && !was_paused {
            events.push(EngineEvent::GameChanged { playing: true });
            // The last window may be the game itself. It must not come back when
            // the game closes behind this app's own window.
            self.forget_window(&mut events);
        }
        self.observe_idle(activity.idle_ms, &mut events);
        self.observe_window(activity, &mut events);
        if was_paused && !is_paused {
            events.push(EngineEvent::GameChanged { playing: false });
        }
        events
    }

    fn observe_idle(&mut self, idle_ms: u64, events: &mut Vec<EngineEvent>) {
        let idle_minutes = u32::try_from(idle_ms / 60_000).unwrap_or(u32::MAX);
        let idle = (idle_minutes > 0).then_some(idle_minutes);
        if idle != self.last_idle_minutes {
            events.push(EngineEvent::IdleChanged {
                idle: idle.is_some(),
                idle_minutes,
            });
            self.last_idle_minutes = idle;
        }
    }

    fn observe_window(&mut self, activity: Activity, events: &mut Vec<EngineEvent>) {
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
            return;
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
            None => self.forget_window(events),
        }
    }

    fn forget_window(&mut self, events: &mut Vec<EngineEvent>) {
        if self.last_window.take().is_some() {
            debug!("No active window detected");
            events.push(EngineEvent::WindowChanged(WindowSnapshot::default()));
        }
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
    // After sleep there would be one poll for each that was missed, all at once.
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        ticker.tick().await;
        let settings = state.settings();
        let activity = source.poll(&state.rules(), &settings);
        let leave_games = settings.let_discord_show_games;
        for event in watcher.observe(activity, leave_games, |game| source.is_running(game)) {
            let _ = engine.send(event).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CountingSource(std::sync::Arc<std::sync::atomic::AtomicUsize>);

    impl ActivitySource for CountingSource {
        fn poll(&mut self, _rules: &[AppRule], _settings: &Settings) -> Activity {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Activity::default()
        }

        fn is_running(&mut self, _game: GameProcess) -> bool {
            false
        }
    }

    #[tokio::test(start_paused = true)]
    async fn polls_missed_while_the_computer_slept_are_not_made_up_for() {
        use crate::application::state::tests::fixture;
        use std::time::Duration;

        let polls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = || polls.load(std::sync::atomic::Ordering::Relaxed);
        let (engine, _events) = tokio::sync::mpsc::channel(100);
        let f = fixture(Vec::new(), Settings::default());
        tokio::spawn(watch(
            CountingSource(polls.clone()),
            f.state.clone(),
            engine,
        ));
        tokio::time::sleep(Duration::from_secs(10)).await;
        let before = count();
        tokio::time::advance(Duration::from_secs(8 * 3600)).await;
        tokio::time::sleep(Duration::from_millis(1)).await;
        assert!(count() - before <= 2, "{} polls at once", count() - before);
    }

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
        observe_game(watcher, activity, false)
    }

    /// `still_runs`: whether a game seen earlier has not been closed yet.
    fn observe_game(
        watcher: &mut WindowWatcher,
        activity: Activity,
        still_runs: bool,
    ) -> Vec<String> {
        events(watcher.observe(activity, true, |_| still_runs))
    }

    fn events(events: Vec<EngineEvent>) -> Vec<String> {
        events
            .into_iter()
            .map(|event| match event {
                EngineEvent::WindowChanged(w) => format!("window:{}", w.process_name),
                EngineEvent::GameChanged { playing } => format!("game:{playing}"),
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

    fn playing(pid: u32) -> Activity {
        Activity {
            game: Some(GameProcess { pid, started_at: 1 }),
            ..Default::default()
        }
    }

    fn with_window(process_name: &str) -> Activity {
        Activity {
            window: window(process_name, "a"),
            ..Default::default()
        }
    }

    #[test]
    fn a_game_is_played_until_its_process_ends() {
        let mut watcher = WindowWatcher::default();
        observe_game(&mut watcher, with_window("code"), true);
        assert_eq!(
            observe_game(&mut watcher, playing(7), true),
            ["game:true", "window:"]
        );
        assert!(observe_game(&mut watcher, playing(7), true).is_empty());
        // Looking at another window is not the end of the game.
        assert_eq!(
            observe_game(&mut watcher, with_window("gimp"), true),
            ["window:gimp"]
        );
        // The window is known before the pause ends, so nothing old is shown.
        assert_eq!(
            observe_game(&mut watcher, with_window("code"), false),
            ["window:code", "game:false"]
        );
        assert!(observe_game(&mut watcher, with_window("code"), true).is_empty());
    }

    #[test]
    fn another_game_continues_the_pause() {
        let mut watcher = WindowWatcher::default();
        assert_eq!(observe_game(&mut watcher, playing(7), true), ["game:true"]);
        assert!(observe_game(&mut watcher, playing(8), false).is_empty());
        assert_eq!(
            observe_game(&mut watcher, Activity::default(), false),
            ["game:false"]
        );
    }

    #[test]
    fn the_pause_lasts_until_every_game_is_closed() {
        let mut watcher = WindowWatcher::default();
        let mut poll = |activity: Activity, running: &[u32]| {
            events(watcher.observe(activity, true, |game| running.contains(&game.pid)))
        };
        assert_eq!(poll(playing(7), &[7]), ["game:true"]);
        assert!(poll(playing(8), &[7, 8]).is_empty());
        assert_eq!(poll(with_window("code"), &[7]), ["window:code"]);
        assert_eq!(poll(with_window("code"), &[]), ["game:false"]);
    }

    #[test]
    fn the_setting_takes_effect_during_a_game() {
        let mut watcher = WindowWatcher::default();
        let mut poll = |activity: Activity, leave_games: bool| {
            events(watcher.observe(activity, leave_games, |_| true))
        };
        // Off: the game is a window like any other.
        let game_window = Activity {
            game: playing(7).game,
            ..with_window("game")
        };
        assert_eq!(poll(game_window.clone(), false), ["window:game"]);
        // Turned on in this app's own window: the game must not stay.
        let own = Activity {
            own_window_focused: true,
            ..Default::default()
        };
        assert_eq!(poll(own.clone(), true), ["game:true", "window:"]);
        assert!(poll(own, true).is_empty());
        assert_eq!(poll(game_window, false), ["window:game", "game:false"]);
    }

    #[test]
    fn a_game_that_closes_behind_our_own_window_ends_the_pause() {
        let mut watcher = WindowWatcher::default();
        observe_game(&mut watcher, playing(7), true);
        let own = Activity {
            own_window_focused: true,
            ..Default::default()
        };
        assert!(observe_game(&mut watcher, own.clone(), true).is_empty());
        assert_eq!(observe_game(&mut watcher, own, false), ["game:false"]);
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
