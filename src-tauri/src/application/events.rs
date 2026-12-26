//! Messages the presence engine reacts to.

use crate::domain::claude_code::ClaudeHookPayload;
use crate::domain::window_presence::WindowSnapshot;

#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Another window or another title became current. An empty process name
    /// means that no app has focus.
    WindowChanged(WindowSnapshot),
    /// The user started or stopped playing a game that Discord shows by itself.
    GameChanged { playing: bool },
    /// Idle status. Sent on every change of the idle-minute count while idle,
    /// and once with `idle: false` when the user becomes active again.
    IdleChanged { idle: bool, idle_minutes: u32 },
    /// A Claude Code HTTP hook event arrived on the localhost receiver.
    ClaudeCodeEvent(ClaudeHookPayload),
    /// The user pinned or unpinned a specific Claude Code chat session.
    SelectClaudeCodeSession(Option<String>),
    /// The user disconnected Claude Code hooks from Settings.
    ClaudeCodeDisconnected,
    /// The shared Discord Application ID selection changed; rebuild the active presence.
    SharedApplicationIdChanged,
    /// Rules or settings that affect what is shown changed.
    ConfigChanged,
}
