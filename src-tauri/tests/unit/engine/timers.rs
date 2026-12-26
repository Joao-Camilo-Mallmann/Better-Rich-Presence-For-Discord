//! The elapsed time Discord shows.

use super::support::*;

const MAIN: &str = "main.rs - project - Visual Studio Code";
const LIB: &str = "lib.rs - project - Visual Studio Code";
const OTHER: &str = "main.rs - other - Visual Studio Code";

#[tokio::test(start_paused = true)]
async fn an_editor_keeps_its_timer_within_a_workspace() {
    let h = Harness::start().await;
    h.window("code.exe", MAIN).await;
    h.wait(100).await;
    assert_eq!(
        h.sent(),
        ["own Visual Studio Code · project | Editing main.rs (Rust)"]
    );
    assert_eq!(h.timer(), 0);
    h.window("code.exe", LIB).await;
    h.wait(100).await;
    assert_eq!(h.timer(), 0);
    h.window("code.exe", OTHER).await;
    h.wait(100).await;
    assert_eq!(h.timer(), 200);
}

/// Rows H and I, kept: any other window restarts the editor timer, and a normal
/// app inherits a running one.
#[tokio::test(start_paused = true)]
async fn another_app_restarts_the_editor_timer_and_inherits_it() {
    let h = Harness::start().await;
    h.window("code.exe", MAIN).await;
    h.wait(100).await;
    h.window("firefox.exe", "").await;
    h.wait(100).await;
    assert_eq!(h.timer(), 0);
    h.window("code.exe", MAIN).await;
    h.wait(100).await;
    assert_eq!(h.timer(), 200);
}

#[tokio::test(start_paused = true)]
async fn a_session_shows_its_own_start() {
    let h = Harness::start().await;
    h.show("gimp.exe").await;
    h.wait(70).await;
    h.hook("UserPromptSubmit").await;
    assert_eq!(h.timer(), 100);
    h.wait(100).await;
    h.hook("Stop").await;
    assert_eq!(h.timer(), 100);
}

/// Correction G: the editor timer after idle.
#[tokio::test(start_paused = true)]
async fn an_editor_after_idle() {
    let h = Harness::start().await;
    h.window("code.exe", MAIN).await;
    h.wait(100).await;
    h.idle(5).await;
    h.wait(1000).await;
    h.idle(0).await;
    assert_eq!(h.timer(), 1100);
    h.window("code.exe", LIB).await;
    h.wait(100).await;
    // Today: jumps back to 0.
    assert_eq!(h.timer(), 0);
}
