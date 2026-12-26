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
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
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
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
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
    assert_eq!(h.sent(), ["7 Firefox | Browsing the web"]);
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
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn a_hidden_app_stays_hidden_after_idle() {
    let h = Harness::start().await;
    h.show("diary.exe").await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.idle(0).await;
    assert_eq!(h.sent(), ["clear"]);
    h.wait(60).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_hidden_app_that_appears_while_idle_is_hidden_on_return() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.sent();
    h.window("diary.exe", "").await;
    h.wait(30).await;
    assert!(h.sent().is_empty());
    assert_eq!(h.preview(), "Away");
    h.idle(0).await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn a_window_that_was_settling_when_idle_began_is_shown_on_return() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.window("gimp.exe", "").await;
    h.wait(1).await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.idle(0).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn turning_idle_detection_off_ends_the_idle_message() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.wait(30).await;
    h.sent();
    h.change_settings(|s| s.idle_enabled = false).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
    h.idle(0).await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
}
