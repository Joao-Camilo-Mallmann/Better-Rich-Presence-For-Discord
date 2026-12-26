//! Tests for what the engine sends when Discord comes back.

use crate::application::engine::should_resend_on_reconnect;
use crate::domain::application_id::DEFAULT_CLIENT_ID;

const SHOWN_CLIENT_ID: u64 = 42;

#[test]
fn reconnect_resends_the_presence_that_was_shown() {
    assert!(should_resend_on_reconnect(true, SHOWN_CLIENT_ID));
}

/// A cleared presence has no Application ID. Sending that sentinel tells the
/// Discord thread to stop its client, which would drop the new connection.
#[test]
fn reconnect_sends_nothing_while_the_presence_is_cleared() {
    assert!(!should_resend_on_reconnect(true, DEFAULT_CLIENT_ID));
}

#[test]
fn reconnect_sends_nothing_while_sharing_is_off() {
    assert!(!should_resend_on_reconnect(false, SHOWN_CLIENT_ID));
}
