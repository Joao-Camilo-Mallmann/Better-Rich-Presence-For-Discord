//! Tests for stale settle work and idle-exit restoration decisions.

use crate::application::engine::{
    is_current_settle_generation, next_settle_generation, should_restore_window_on_idle_exit,
};

#[test]
fn stale_queued_settle_messages_are_rejected_after_invalidation() {
    let queued_generation = 8;
    let current_generation = next_settle_generation(queued_generation);

    assert!(!is_current_settle_generation(
        queued_generation,
        current_generation
    ));
    assert!(is_current_settle_generation(
        current_generation,
        current_generation
    ));
}

#[test]
fn idle_exit_restores_window_when_no_presence_was_saved() {
    assert!(should_restore_window_on_idle_exit(false, false));
}

#[test]
fn idle_exit_keeps_saved_presence_when_no_claude_override_is_active() {
    assert!(!should_restore_window_on_idle_exit(false, true));
}

#[test]
fn idle_exit_restores_window_when_claude_code_owned_the_presence() {
    assert!(should_restore_window_on_idle_exit(true, true));
}
