//! Claude Code session presence.

use super::support::*;
use crate::services::engine::*;

#[test]
fn test_claude_code_presence_resolves_catalog_icon_and_session_timestamp() {
    let session = ClaudeSession {
        session_id: "sess-1".to_string(),
        project_name: Some("Better-RPC".to_string()),
        cwd: Some("/work/Better-RPC".to_string()),
        transcript_path: None,
        chat_title: Some("Fix rich preview".to_string()),
        has_explicit_title: true,
        model: Some("Claude Opus 4.6".to_string()),
        git_branch: Some("main".to_string()),
        permission_mode: None,
        activity: crate::domain::claude_code::ClaudeActivity::EditingFile(Some(
            "engine.rs".to_string(),
        )),
        started_at: 1_700_000_000,
        last_event_at: 1_700_000_050,
    };
    let data = prepared(build_claude_code_presence(&session, 2, true));
    assert_eq!(
        data.activity_name,
        crate::domain::presence::DEFAULT_ACTIVITY_NAME
    );
    assert_eq!(data.details, "Claude Code · Better-RPC");
    assert_eq!(data.state, "Editing engine.rs · Fix rich preview");
    assert_eq!(data.large_text, "Claude Opus 4.6 · main · 2 chats");
    assert_eq!(data.timestamp, 1_700_000_000);
    assert!(
        data.large_image.starts_with("https://cdn.jsdelivr.net/")
            && data.large_image.ends_with("/claude.png"),
        "{}",
        data.large_image
    );
}

#[test]
fn test_resolve_timestamp_honors_explicit_session_timestamp() {
    // Explicit session start overrides prior shared-client timestamp.
    assert_eq!(resolve_timestamp(1, 100, 1, 250, 300), 250);
    // Zero requested timestamp preserves existing timer on the same client.
    assert_eq!(resolve_timestamp(1, 100, 1, 0, 300), 100);
    // Zero requested timestamp starts fresh when switching client IDs.
    assert_eq!(resolve_timestamp(1, 100, 2, 0, 300), 300);
}
