//! Whether Discord is reachable, and who is signed in there.

use serde::{Deserialize, Serialize};

/// Lifecycle state of the Discord connection and presence engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenceState {
    /// Not connected to Discord.
    #[default]
    Disconnected,
    /// Connected to IPC but waiting for Discord Ready event.
    WaitingDiscord,
    /// Fully connected and operational.
    Connected,
    /// Nothing is sent while the user plays a game that Discord shows by itself.
    PausedByGame,
    /// Currently pushing an activity update.
    Updating,
}

/// Snapshot of the Discord IPC connection health, emitted to the frontend.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConnectionInfo {
    /// Whether the IPC pipe is connected.
    pub connected: bool,
    /// Current lifecycle state.
    pub state: PresenceState,
    /// Last error message, if any.
    pub last_error: Option<String>,
    /// How many reconnect attempts have been made since last success.
    pub reconnect_attempts: u32,
}

/// The Discord account the activity is shown on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscordUser {
    pub id: String,
    pub username: String,
    pub avatar_url: String,
}
