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
    assert_eq!(h.sent(), ["7 Firefox | Browsing the web"]);
}

#[tokio::test(start_paused = true)]
async fn an_invalid_id_in_a_rule_is_ignored() {
    for id in ["", "0", "abc"] {
        let h = Harness::with(rules_with_own_id(id), settings()).await;
        h.window("firefox.exe", "").await;
        h.wait(3).await;
        assert_eq!(h.sent(), ["own Firefox | Browsing the web"], "{id:?}");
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
    assert_eq!(
        h.sent(),
        [format!("{} Firefox | Browsing the web", "2".repeat(18))]
    );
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
    assert_eq!(
        h.sent(),
        [format!("{} Firefox | Browsing the web", "2".repeat(18))]
    );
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
    assert_eq!(h.sent(), ["own Firefox | Browsing the web"]);
    h.change_settings(|s| s.use_custom_discord_application_id = false)
        .await;
    assert_eq!(h.sent()[0], "StopClient");
}

#[tokio::test(start_paused = true)]
async fn an_app_with_its_own_application_stays_when_the_shared_one_is_removed() {
    let mut settings = settings();
    settings.use_custom_discord_application_id = false;
    if settings.shared_client_id().is_some() {
        return; // This build ships with an application.
    }
    settings.use_custom_discord_application_id = true;
    let h = Harness::with(rules_with_own_id("7"), settings).await;
    h.show("firefox.exe").await;
    h.change_settings(|s| s.use_custom_discord_application_id = false)
        .await;
    assert!(h.sent().is_empty());
    // An app that needs the shared one has nothing to connect with.
    h.window("gimp.exe", "").await;
    h.wait(30).await;
    assert_eq!(h.sent(), ["StopClient"]);
}

#[tokio::test(start_paused = true)]
async fn the_client_stops_after_a_hidden_app_when_there_is_no_application() {
    let mut settings = settings();
    settings.use_custom_discord_application_id = false;
    if settings.shared_client_id().is_some() {
        return; // This build ships with an application.
    }
    let h = Harness::with(rules_with_own_id("7"), settings).await;
    h.show("firefox.exe").await;
    h.window("diary.exe", "").await;
    assert_eq!(h.sent(), ["clear"]);
    // Nothing is shown, but the client of Firefox is still connected.
    h.window("gimp.exe", "").await;
    h.wait(30).await;
    assert_eq!(h.sent(), ["StopClient"]);
}

#[tokio::test(start_paused = true)]
async fn an_app_whose_own_id_was_also_the_shared_one_keeps_it() {
    let h = Harness::with(rules_with_own_id(OWN_ID), settings()).await;
    h.show("firefox.exe").await;
    h.sent();
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    h.wait(30).await;
    assert!(h.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_app_that_was_settling_goes_out_once_and_only_with_the_new_id() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.sent();
    h.window("gimp.exe", "").await;
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    h.wait(30).await;
    assert_eq!(h.sent(), [format!("{} GIMP | Designing", "2".repeat(18))]);
}

#[tokio::test(start_paused = true)]
async fn a_new_shared_id_while_idle_does_not_bring_a_hidden_app_back() {
    let h = Harness::start().await;
    h.show("firefox.exe").await;
    h.idle(5).await;
    h.window("diary.exe", "").await;
    h.sent();
    h.change_settings(|s| s.discord_application_id = "2".repeat(18))
        .await;
    assert_eq!(h.sent(), [format!("{} Away | Idle", "2".repeat(18))]);
    h.idle(0).await;
    assert_eq!(h.sent(), ["clear"]);
}

#[tokio::test(start_paused = true)]
async fn the_name_of_the_shared_application_never_replaces_the_app() {
    let mut settings = settings();
    settings.discord_application_id = NAMED_ID.to_string();
    let h = Harness::with(rules(), settings).await;
    // One app without a rule, and one with a rule.
    h.window("chrome.exe", "").await;
    h.wait(3).await;
    assert_eq!(
        h.sent(),
        [format!("{NAMED_ID} Google Chrome | Browsing the web")]
    );
    h.window("firefox.exe", "").await;
    h.wait(30).await;
    assert_eq!(h.sent(), [format!("{NAMED_ID} Firefox | Browsing the web")]);
}
