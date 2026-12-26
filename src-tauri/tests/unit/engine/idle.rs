//! Going idle and coming back.

use super::support::*;

#[tokio::test(start_paused = true)]
async fn the_idle_message_appears_at_the_threshold() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(4).await;
    assert!(h.sent().is_empty());
    h.idle(5).await;
    assert_eq!(h.sent(), ["own Away | Idle"]);
    h.idle(6).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn idle_detection_can_be_off() {
    let mut settings = settings();
    settings.idle_enabled = false;
    let h = Harness::with(rules(), settings).await;
    h.show("firefox.exe").await;
    h.idle(30).await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn coming_back_shows_the_app_with_a_new_timer() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.sent();
    h.wait(1200).await;
    h.idle(0).await;
    assert_eq!(h.sent(), ["own Firefox | Working"]);
    assert_eq!(h.timer(), 1230);
}

#[tokio::test(start_paused = true)]
async fn a_window_that_changed_while_idle_is_shown_afterwards() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    h.idle(0).await;
    assert_eq!(h.sent(), ["own GIMP | Working"]);
}

#[tokio::test(start_paused = true)]
async fn an_app_with_its_own_application_returns_with_it() {
    let mut list = rules();
    list[0].client_id = Some("7".to_string());
    let h = Harness::with(list, settings()).await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    assert_eq!(h.sent(), ["own Away | Idle"]);
    h.wait(30).await;
    h.idle(0).await;
    assert_eq!(h.sent(), ["7 Firefox | Working"]);
}

#[tokio::test(start_paused = true)]
async fn a_session_stays_hidden_while_idle_and_returns() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.idle(5).await;
    h.sent();
    h.hook("UserPromptSubmit").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    h.idle(0).await;
    assert_eq!(h.sent(), ["own Claude Code · app | Thinking"]);
}

#[tokio::test(start_paused = true)]
async fn a_session_that_ended_while_idle_gives_way_to_the_window() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.hook("UserPromptSubmit").await;
    h.wait(30).await;
    h.idle(5).await;
    h.sent();
    h.hook("SessionEnd").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    h.idle(0).await;
    assert_eq!(h.sent(), ["own GIMP | Working"]);
}

/// Correction B: a hidden app before idle.
#[tokio::test(start_paused = true)]
async fn a_hidden_app_before_idle() {
    let h = Harness::start().await;
    h.show("diary.exe").await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.idle(0).await;
    // Today: the default presence, although the app is hidden.
    assert_eq!(h.sent(), ["own Browsing the PC | Just chilling..."]);
}

/// Correction C: a hidden app that appears while idle.
#[tokio::test(start_paused = true)]
async fn a_hidden_app_while_idle() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.sent();
    h.window("diary.exe", "").await;
    // Today: ["clear"], and the return shows Firefox.
    assert_eq!(h.sent(), ["clear"]);
    h.wait(30).await;
    h.idle(0).await;
    assert_eq!(h.sent(), ["own Firefox | Working"]);
}

/// Correction D: a window that was still settling when the user went idle.
#[tokio::test(start_paused = true)]
async fn a_window_that_was_settling_when_idle_began() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.window("gimp.exe", "").await;
    h.wait(1).await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.idle(0).await;
    // Today: Firefox, the app before it.
    assert_eq!(h.sent(), ["own Firefox | Working"]);
}

/// Correction K: idle detection turned off before the return was reported.
#[tokio::test(start_paused = true)]
async fn idle_detection_turned_off_while_idle() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.change_settings(|s| s.idle_enabled = false).await;
    h.idle(0).await;
    h.wait(60).await;
    // Today: stuck on the idle message.
    assert!(h.sent().is_empty());
}
