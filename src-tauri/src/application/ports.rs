//! What the use cases need from the outside world.

use std::future::Future;

use crate::application::error::AppError;
use crate::domain::claude_code::{ClaudeCodeStatus, ClaudeSessionMetadata};
use crate::domain::connection::{ConnectionInfo, DiscordUser, PresenceState};
use crate::domain::presence::{PresenceData, PriorityInfo};
use crate::domain::rule::AppRule;
use crate::domain::settings::Settings;
use crate::domain::tray::TraySnapshot;

/// Something the window or the tray shows has changed.
#[derive(Debug, Clone)]
pub enum UiEvent {
    PresenceUpdated(Option<PresenceData>),
    StateChanged(PresenceState),
    ConnectionChanged(ConnectionInfo),
    PriorityInfo(PriorityInfo),
    DiscordUser(Option<DiscordUser>),
    SettingsUpdated(Settings),
    ClaudeCodeStatus(ClaudeCodeStatus),
    Tray(TraySnapshot),
}

/// Shows changes in the window and the tray. It gets finished data and must not
/// read the state: a caller may be holding its lock.
pub trait UiNotifier: Send + Sync {
    fn notify(&self, event: UiEvent);
}

/// Keeps the user's rules and settings between runs.
pub trait ConfigStore: Send + Sync {
    fn save_rules(&self, rules: &[AppRule]) -> Result<(), AppError>;
    fn save_settings(&self, settings: &Settings) -> Result<(), AppError>;
}

/// Name and icon hash of an application registered with Discord.
pub type DiscordApp = (String, String);

/// Facts the engine looks up while it prepares a presence.
pub trait EngineLookups: Send + Sync {
    fn discord_app(&self, client_id: u64) -> impl Future<Output = Option<DiscordApp>> + Send;

    fn claude_metadata(
        &self,
        transcript_path: Option<String>,
        cwd: Option<String>,
    ) -> impl Future<Output = Option<ClaudeSessionMetadata>> + Send;
}
