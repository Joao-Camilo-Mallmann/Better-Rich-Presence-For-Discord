//! The boundary to Discord: commands go out through a channel, events come back
//! through a callback. How the connection works is known only to
//! `infrastructure/discord.rs`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use crate::domain::connection::DiscordUser;
use crate::domain::presence::PresenceData;

/// Commands sent to the Discord thread.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    /// Set/update the current activity on Discord.
    SetActivity { client_id: u64, data: PresenceData },
    /// Clear the current activity.
    ClearActivity,
    /// There is no application to connect with: disconnect and wait for one.
    StopClient,
    /// Disconnect for good: the app is closing.
    Disconnect,
}

/// What the Discord thread reports back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscordEvent {
    /// Connected, with the signed-in account.
    Ready(DiscordUser),
    /// The connection was lost.
    Lost,
}

/// A cloneable handle to send commands to the Discord thread.
#[derive(Clone)]
pub struct DiscordHandle {
    commands: Sender<EngineCommand>,
    connected: Arc<AtomicBool>,
}

/// The Discord thread's end of the channel.
pub struct DiscordLink {
    pub commands: Receiver<EngineCommand>,
    /// Kept up to date by the Discord thread.
    pub connected: Arc<AtomicBool>,
}

/// Creates both ends. The thread is started later, once the state that receives
/// its events exists.
pub fn discord_channel() -> (DiscordHandle, DiscordLink) {
    let (sender, receiver) = channel();
    let connected = Arc::new(AtomicBool::new(false));
    (
        DiscordHandle {
            commands: sender,
            connected: Arc::clone(&connected),
        },
        DiscordLink {
            commands: receiver,
            connected,
        },
    )
}

impl DiscordHandle {
    pub fn send(&self, command: EngineCommand) {
        if let Err(error) = self.commands.send(command) {
            log::error!("Failed to send command: {error}");
        }
    }

    /// Whether the Discord client reports itself as connected.
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Acquire)
    }
}
