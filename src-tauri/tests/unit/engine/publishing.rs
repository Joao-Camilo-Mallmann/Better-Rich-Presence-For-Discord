//! When a window reaches Discord: settle delay, rate limit, clearing, sharing.

use super::support::*;

#[tokio::test(start_paused = true)]
async fn nothing_is_sent_before_an_app_is_seen() {
    let h = Harness::start().await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
    assert!(h.shows_nothing());
}

#[tokio::test(start_paused = true)]
async fn changing_a_setting_before_an_app_is_seen_sends_nothing() {
    let h = Harness::start().await;
    h.change_settings(|s| s.onboarding_completed = true).await;
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    h.wait(5).await;
    assert!(h.sent().is_empty());
    // Nothing was sent, so the first app only has to settle.
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    assert_eq!(
        h.sent(),
        [format!("{} Firefox | Browsing the web", "2".repeat(18))]
    );
}

#[tokio::test(start_paused = true)]
async fn an_app_left_during_a_slow_lookup_is_never_published() {
    let mut list = rules();
    list[2].client_id = Some("8".to_string());
    let h = Harness::with(list, settings()).await;
    h.window("gimp.exe", "").await;
    h.wait(4).await;
    h.window("firefox.exe", "").await;
    h.wait(30).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn a_window_is_published_after_the_settle_delay() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(2).await;
    assert!(h.sent().is_empty());
    h.wait(1).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
    assert_eq!(h.preview(), "Firefox");
}

#[tokio::test(start_paused = true)]
async fn an_app_passed_through_quickly_is_never_published() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(1).await;
    h.window("gimp.exe", "").await;
    h.wait(60).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn only_the_latest_update_waits_for_the_rate_limit() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
    h.window("gimp.exe", "").await;
    h.wait(4).await;
    h.window("krita.exe", "").await;
    h.wait(4).await;
    assert!(h.sent().is_empty());
    assert_eq!(h.preview(), "Firefox");
    h.wait(7).await;
    assert_eq!(h.sent(), ["own Krita | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn a_longer_interval_from_the_settings_is_respected() {
    let mut settings = settings();
    settings.debounce_seconds = 40;
    let h = Harness::with(rules(), settings).await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.wait(35).await;
    assert!(h.sent().is_empty());
    h.wait(5).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
}

#[tokio::test(start_paused = true)]
async fn the_same_content_is_not_sent_again() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.window("firefox.exe", "Another page").await;
    h.wait(60).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_hidden_app_clears_at_once_and_drops_what_waits() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.wait(4).await;
    h.window("diary.exe", "").await;
    assert_eq!(h.sent(), ["clear"]);
    h.wait(60).await;
    assert!(h.sent().is_empty());
    assert!(h.shows_nothing());
    h.show("firefox.exe").await;
    assert_eq!(h.preview(), "Firefox");
}

#[tokio::test(start_paused = true)]
async fn no_app_and_a_sensitive_app_without_a_rule_clear() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.window("", "").await;
    assert_eq!(h.sent(), ["clear"]);
    h.show("firefox.exe").await;
    h.window("1password.exe", "Personal Vault").await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn with_sharing_off_the_preview_follows_without_sending_or_waiting() {
    let mut settings = settings();
    settings.global_enabled = false;
    let h = Harness::with(rules(), settings).await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    assert_eq!(h.preview(), "Firefox");
    h.window("gimp.exe", "").await;
    h.wait(3).await;
    assert_eq!(h.preview(), "GIMP");
    assert!(h.sent().is_empty());

    h.change_settings(|s| s.global_enabled = true).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
    h.change_settings(|s| s.global_enabled = false).await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn turning_sharing_on_publishes_nothing_while_the_app_is_hidden() {
    let h = Harness::start().await;
    h.show("diary.exe").await;
    h.change_settings(|s| s.global_enabled = false).await;
    h.sent();
    h.change_settings(|s| s.global_enabled = true).await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn turning_sharing_on_while_idle_sends_the_idle_message() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.change_settings(|s| s.global_enabled = false).await;
    h.sent();
    h.change_settings(|s| s.global_enabled = true).await;
    assert_eq!(h.sent(), ["own Away | Idle"]);
}

#[tokio::test(start_paused = true)]
async fn turning_sharing_off_and_on_quickly_keeps_the_presence() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    for sharing in [false, true] {
        let mut next = h.f.state.settings();
        next.global_enabled = sharing;
        h.f.state.update_settings(next).unwrap();
    }
    h.change_settings(|_| {}).await;
    assert_eq!(h.sent(), ["clear", "own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_sends_the_current_presence_outside_the_limit() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.sent();
    h.set_connected(false).await;
    h.set_connected(true).await;
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_while_cleared_sends_nothing() {
    let h = Harness::start().await;
    h.show("diary.exe").await;
    h.set_connected(false).await;
    h.set_connected(true).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_rule_edit_is_applied_at_once() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.f.state
        .edit_rules(|list| {
            list[2].state = "Drawing".to_string();
            true
        })
        .unwrap();
    h.change_settings(|_| {}).await;
    assert_eq!(h.sent(), ["own GIMP | Drawing"]);
}

#[tokio::test(start_paused = true)]
async fn turning_sharing_on_sends_the_current_app_and_not_the_one_before() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.change_settings(|s| s.global_enabled = false).await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.change_settings(|s| s.global_enabled = true).await;
    assert_eq!(h.sent(), ["own GIMP | Designing"]);
    h.wait(60).await;
    assert!(h.sent().is_empty());
}
