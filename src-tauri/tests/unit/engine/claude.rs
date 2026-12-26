//! Claude Code sessions against windows.

use super::support::*;
use crate::application::events::EngineEvent;

const CLAUDE: &str = "own Claude Code · app | Thinking";

#[tokio::test(start_paused = true)]
async fn a_session_replaces_an_app_below_it_at_once() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.hook("UserPromptSubmit").await;
    assert_eq!(h.sent(), [CLAUDE]);
}

#[tokio::test(start_paused = true)]
async fn a_session_takes_over_from_a_window_that_was_settling() {
    let h = Harness::start().await;
    h.window("gimp.exe", "").await;
    h.hook("UserPromptSubmit").await;
    h.wait(60).await;
    assert_eq!(h.sent(), [CLAUDE]);
}

#[tokio::test(start_paused = true)]
async fn an_app_above_it_keeps_its_place_and_its_settle_delay() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(1).await;
    h.hook("UserPromptSubmit").await;
    h.wait(1).await;
    assert!(h.sent().is_empty());
    h.wait(1).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn an_app_above_it_replaces_the_session_after_settling() {
    let h = Harness::start().await;
    h.hook("UserPromptSubmit").await;
    h.wait(30).await;
    h.sent();
    h.window("firefox.exe", "").await;
    assert!(h.sent().is_empty());
    h.wait(3).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn a_waiting_session_update_does_not_delay_an_app_above_it() {
    let h = Harness::start().await;
    h.hook("UserPromptSubmit").await;
    assert_eq!(h.sent(), [CLAUDE]);
    h.wait(10).await;
    h.hook("Stop").await;
    h.window("firefox.exe", "").await;
    h.wait(5).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn a_window_below_the_shown_session_changes_nothing() {
    let h = Harness::start().await;
    h.hook("UserPromptSubmit").await;
    h.wait(30).await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_window_change_lets_a_running_session_take_over_at_once() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.hook("UserPromptSubmit").await;
    assert!(h.sent().is_empty());
    h.window("gimp.exe", "").await;
    assert_eq!(h.sent(), [CLAUDE]);
}

#[tokio::test(start_paused = true)]
async fn the_window_returns_at_once_when_the_session_ends() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.hook("UserPromptSubmit").await;
    h.wait(30).await;
    h.sent();
    h.hook("SessionEnd").await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn the_window_returns_when_the_session_expires() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.hook("Stop").await;
    h.wait(30).await;
    h.sent();
    h.wait(60 * 60).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn the_window_returns_when_the_hooks_are_disconnected_or_turned_off() {
    for turn_off in [false, true] {
        let h = Harness::start().await;
        h.show("gimp.exe").await;
        h.hook("UserPromptSubmit").await;
        h.wait(30).await;
        h.sent();
        if turn_off {
            h.change_settings(|s| s.claude_code_enabled = false).await;
        } else {
            h.send(EngineEvent::ClaudeCodeDisconnected).await;
        }
        assert_eq!(h.sent(), ["own GIMP | Designing"], "turn_off: {turn_off}");
        assert_eq!(h.f.state.claude_code().active_sessions, 0);
    }
}

#[tokio::test(start_paused = true)]
async fn hooks_are_ignored_while_the_integration_is_off() {
    let mut settings = settings();
    settings.claude_code_enabled = false;
    let h = Harness::with(rules(), settings).await;
    h.show("gimp.exe").await;
    h.hook("UserPromptSubmit").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    assert_eq!(h.f.state.claude_code().active_sessions, 0);
}

#[tokio::test(start_paused = true)]
async fn moving_the_entry_decides_at_once() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.hook("UserPromptSubmit").await;
    assert!(h.sent().is_empty());
    h.f.state
        .edit_rules(|list| {
            list.swap(0, 1);
            true
        })
        .unwrap();
    h.send(EngineEvent::ConfigChanged).await;
    assert_eq!(h.sent(), [CLAUDE]);
    h.wait(30).await;
    h.f.state
        .edit_rules(|list| {
            list.swap(0, 1);
            true
        })
        .unwrap();
    h.send(EngineEvent::ConfigChanged).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn pinning_is_reported_and_an_unchanged_pin_is_not() {
    let h = Harness::start().await;
    h.hook("UserPromptSubmit").await;
    h.wait(30).await;
    h.sent();
    h.send(EngineEvent::SelectClaudeCodeSession(Some("s1".to_string())))
        .await;
    let status = h.f.state.claude_code();
    assert_eq!(status.pinned_session_id.as_deref(), Some("s1"));
    assert_eq!(status.sessions.len(), 1);
    h.send(EngineEvent::SelectClaudeCodeSession(None)).await;
    assert_eq!(h.f.state.claude_code().pinned_session_id, None);
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_priority_note_ends_when_a_session_takes_over() {
    use crate::domain::window_presence::WindowSnapshot;

    let h = Harness::start().await;
    let prioritized = |name: &str| {
        EngineEvent::WindowChanged(WindowSnapshot {
            process_name: name.to_string(),
            is_prioritized: true,
            foreground_app: Some("notepad.exe".to_string()),
            ..Default::default()
        })
    };
    h.send(prioritized("firefox.exe")).await;
    assert_eq!(h.note(), "firefox.exe");
    h.hook("UserPromptSubmit").await;
    assert_eq!(h.note(), "firefox.exe");
    h.send(prioritized("gimp.exe")).await;
    assert_eq!(h.note(), "none");
}

/// The Now view has no other way to learn it, and may start listening late.
#[tokio::test(start_paused = true)]
async fn the_priority_note_is_repeated_with_the_window() {
    let h = Harness::start().await;
    let notes = || {
        let events = h.f.ui.0.lock().unwrap();
        events
            .iter()
            .filter(|event| matches!(event, crate::application::ports::UiEvent::PriorityInfo(_)))
            .count()
    };
    h.window("firefox.exe", "").await;
    let first = notes();
    assert!(first > 0);
    h.window("firefox.exe", "Another page").await;
    assert!(notes() > first);
}
