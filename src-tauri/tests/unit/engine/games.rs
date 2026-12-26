//! Games, which Discord shows by itself.

use super::support::*;

#[tokio::test(start_paused = true)]
async fn a_game_clears_what_is_shown_at_once() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.game(true).await;
    assert_eq!(h.sent(), ["clear"]);
    assert_eq!(h.band(), "PausedByGame");
    h.wait(60).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn nothing_is_sent_while_a_game_runs() {
    let h = Harness::start().await;
    h.game(true).await;
    h.window("firefox.exe", "").await;
    h.idle(5).await;
    h.hook("UserPromptSubmit").await;
    h.idle(0).await;
    h.window("gimp.exe", "").await;
    h.change_settings(|s| s.share_window_titles = true).await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    assert_eq!(h.band(), "PausedByGame");
}

#[tokio::test(start_paused = true)]
async fn an_app_that_was_settling_or_waiting_is_dropped() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.game(true).await;
    h.wait(60).await;
    assert!(!h.sent().iter().any(|sent| sent.contains("Firefox")));

    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.window("gimp.exe", "").await;
    h.wait(4).await;
    h.sent();
    h.game(true).await;
    h.wait(60).await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn the_current_app_settles_after_the_game() {
    let h = Harness::start().await;
    h.game(true).await;
    h.window("firefox.exe", "").await;
    h.wait(600).await;
    h.game(false).await;
    assert_eq!(h.band(), "Connected");
    assert!(h.sent().is_empty());
    h.wait(3).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
    // The time spent in the game is not the app's.
    assert_eq!(h.timer(), 603);
}

#[tokio::test(start_paused = true)]
async fn a_hidden_app_after_the_game_shows_nothing() {
    let h = Harness::start().await;
    h.game(true).await;
    h.window("diary.exe", "").await;
    h.game(false).await;
    h.wait(60).await;
    assert!(!h.sent().iter().any(|sent| sent != "clear"));
}

#[tokio::test(start_paused = true)]
async fn someone_who_left_during_the_game_is_away_afterwards() {
    let h = Harness::start().await;
    h.game(true).await;
    h.window("firefox.exe", "").await;
    h.idle(5).await;
    assert!(h.sent().is_empty());
    h.game(false).await;
    assert_eq!(h.sent(), ["own Away | Idle"]);
}

#[tokio::test(start_paused = true)]
async fn a_claude_code_session_returns_after_the_game() {
    let h = Harness::start().await;
    h.game(true).await;
    h.hook("UserPromptSubmit").await;
    assert!(h.sent().is_empty());
    h.game(false).await;
    assert_eq!(h.sent(), ["own Claude Code · app | Thinking"]);
}

#[tokio::test(start_paused = true)]
async fn a_restart_of_discord_sends_nothing_during_a_game() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.game(true).await;
    h.sent();
    h.set_connected(false).await;
    // Nothing would be sent, so there is no connection to miss.
    assert_eq!(h.band(), "PausedByGame");
    h.set_connected(true).await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    assert_eq!(h.band(), "PausedByGame");
}

#[tokio::test(start_paused = true)]
async fn the_now_view_drops_its_note_during_a_game() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.game(true).await;
    assert_eq!(h.note(), "none");
}
