//! Sends changes to the window as Tauri events, and to the tray.

use tauri::{AppHandle, Emitter, Manager};

use super::tray::TrayController;
use crate::application::ports::{UiEvent, UiNotifier};

pub struct TauriUiNotifier(pub AppHandle);

impl UiNotifier for TauriUiNotifier {
    fn notify(&self, event: UiEvent) {
        let app = &self.0;
        let _ = match &event {
            UiEvent::PresenceUpdated(presence) => app.emit("presence-updated", presence),
            UiEvent::StateChanged(state) => app.emit("state-changed", state),
            UiEvent::ConnectionChanged(connection) => app.emit("connection-changed", connection),
            UiEvent::PriorityInfo(info) => app.emit("priority-info", info),
            UiEvent::DiscordUser(user) => app.emit("discord-user-updated", user),
            UiEvent::SettingsUpdated(settings) => app.emit("settings-updated", settings),
            UiEvent::ClaudeCodeStatus(status) => app.emit("claude-code-status-changed", status),
            UiEvent::Tray(snapshot) => {
                if let Some(tray) = app.try_state::<TrayController>() {
                    tray.apply(snapshot);
                }
                Ok(())
            }
        };
    }
}
