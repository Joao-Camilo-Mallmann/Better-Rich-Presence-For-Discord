//! Which Discord application a presence is published with.

use super::support::*;

fn rules_with_own_id(id: &str) -> Vec<crate::domain::rule::AppRule> {
    let mut list = rules();
    list[0].client_id = Some(id.to_string());
    list
}

#[tokio::test(start_paused = true)]
async fn a_rule_may_have_its_own_application() {
    let h = Harness::with(rules_with_own_id("7"), settings()).await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    assert_eq!(h.sent(), ["7 Firefox | Working"]);
}

#[tokio::test(start_paused = true)]
async fn an_invalid_id_in_a_rule_is_ignored() {
    for id in ["", "0", "abc"] {
        let h = Harness::with(rules_with_own_id(id), settings()).await;
        h.window("firefox.exe", "").await;
        h.wait(3).await;
        assert_eq!(h.sent(), ["own Firefox | Working"], "{id:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_new_shared_id_is_used_without_waiting() {
    let h = Harness::start().await;
    h.window("firefox.exe", "").await;
    h.wait(3).await;
    h.sent();
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    assert_eq!(h.sent(), [format!("{} Firefox | Working", "2".repeat(18))]);
}

#[tokio::test(start_paused = true)]
async fn a_new_shared_id_while_idle_moves_the_idle_message() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    assert_eq!(h.sent(), ["own Away | Idle"]);
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    assert_eq!(h.sent(), [format!("{} Away | Idle", "2".repeat(18))]);
    h.idle(0).await;
    h.wait(15).await;
    assert_eq!(h.sent(), [format!("{} Firefox | Working", "2".repeat(18))]);
}

#[tokio::test(start_paused = true)]
async fn without_an_application_nothing_is_sent_until_there_is_one() {
    let mut settings = settings();
    settings.use_custom_discord_application_id = false;
    let has_built_in = settings.shared_client_id().is_some();
    let h = Harness::with(rules(), settings).await;
    if has_built_in {
        return; // This build ships with an application.
    }
    h.show("firefox.exe").await;
    assert_eq!(h.preview(), "Firefox");
    h.change_settings(|s| s.use_custom_discord_application_id = true)
        .await;
    assert_eq!(h.sent(), ["own Firefox | Working"]);
    h.change_settings(|s| s.use_custom_discord_application_id = false)
        .await;
    assert_eq!(h.sent()[0], "StopClient");
}
