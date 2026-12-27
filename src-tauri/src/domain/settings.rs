//! User settings and their defaults.

use serde::{Deserialize, Serialize};

use crate::domain::application_id::{effective_discord_application_id, uses_custom_id};
use crate::domain::claude_code::{DEFAULT_CLAUDE_CODE_PORT, DEFAULT_CLAUDE_CODE_TIMEOUT_MINUTES};

fn default_claude_code_enabled() -> bool {
    true
}

fn default_claude_code_port() -> u16 {
    DEFAULT_CLAUDE_CODE_PORT
}

fn default_claude_code_timeout_minutes() -> u32 {
    DEFAULT_CLAUDE_CODE_TIMEOUT_MINUTES
}

fn default_claude_code_show_chat_title() -> bool {
    true
}

fn default_update_check_enabled() -> bool {
    true
}

fn default_let_discord_show_games() -> bool {
    true
}

// Existing installations have already completed their initial setup.
fn default_onboarding_completed() -> bool {
    true
}

/// User-configurable application settings, persisted via `tauri-plugin-store`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// User-owned Discord Application ID; persisted locally.
    #[serde(default)]
    pub discord_application_id: String,
    /// Whether to use the user's own Application ID instead of the built-in one.
    /// Read it through [`Settings::uses_custom_application_id`].
    #[serde(default)]
    pub use_custom_discord_application_id: bool,
    /// Whether the first-run guide has been completed or skipped.
    /// Missing values are treated as completed to avoid showing onboarding to existing users.
    #[serde(default = "default_onboarding_completed")]
    pub onboarding_completed: bool,
    /// Whether idle detection is enabled.
    pub idle_enabled: bool,
    /// Minutes of inactivity before switching to Idle presence.
    pub idle_threshold_minutes: u32,
    /// Custom message shown when idle.
    pub idle_message: String,
    /// Whether the app should start with the OS.
    pub autostart_enabled: bool,
    /// Minimum seconds between processing window-change events (debounce).
    pub debounce_seconds: u64,
    /// Seconds to wait before committing a window change (anti-flicker).
    pub settle_delay_seconds: u64,
    /// Whether priority mode is enabled (scans background tasks for higher priority rules).
    pub priority_mode_enabled: bool,
    /// Master switch to enable/disable the rich presence entirely.
    pub global_enabled: bool,
    /// Whether an active Claude Code session takes priority over window detection.
    #[serde(default = "default_claude_code_enabled")]
    pub claude_code_enabled: bool,
    /// Localhost port for the Claude Code HTTP hook receiver.
    #[serde(default = "default_claude_code_port")]
    pub claude_code_port: u16,
    /// Minutes of inactivity before a waiting Claude Code session auto-expires.
    #[serde(default = "default_claude_code_timeout_minutes")]
    pub claude_code_timeout_minutes: u32,
    /// Whether to include the active chat title in Discord's `state` line.
    #[serde(default = "default_claude_code_show_chat_title")]
    pub claude_code_show_chat_title: bool,
    /// Whether new versions are looked up automatically.
    #[serde(default = "default_update_check_enabled")]
    pub update_check_enabled: bool,
    /// Whether generated presences may carry window-title text (page,
    /// document and media titles). Off unless the user turns it on, also for
    /// settings saved by a version that did not have the field.
    #[serde(default)]
    pub share_window_titles: bool,
    /// Whether games are left to Discord, which shows them by itself.
    #[serde(default = "default_let_discord_show_games")]
    pub let_discord_show_games: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            discord_application_id: String::new(),
            use_custom_discord_application_id: false,
            onboarding_completed: false,
            idle_enabled: true,
            idle_threshold_minutes: 5,
            idle_message: String::from("Away"),
            autostart_enabled: false,
            debounce_seconds: 2,
            settle_delay_seconds: 3,
            priority_mode_enabled: true,
            global_enabled: true,
            claude_code_enabled: default_claude_code_enabled(),
            claude_code_port: default_claude_code_port(),
            claude_code_timeout_minutes: default_claude_code_timeout_minutes(),
            claude_code_show_chat_title: default_claude_code_show_chat_title(),
            update_check_enabled: default_update_check_enabled(),
            share_window_titles: false,
            let_discord_show_games: default_let_discord_show_games(),
        }
    }
}

impl Settings {
    /// The settings to start with when none were saved. 1.1.1 saved them only
    /// after a change, but its app list at the first start, so a list without
    /// settings belongs to someone who already uses the app.
    pub fn when_none_saved(has_app_list: bool) -> Self {
        Self {
            onboarding_completed: has_app_list,
            ..Self::default()
        }
    }

    /// Whether this build uses the user's own Application ID.
    pub fn uses_custom_application_id(&self) -> bool {
        uses_custom_id(
            cfg!(debug_assertions),
            self.use_custom_discord_application_id,
        )
    }

    /// The Application ID for apps without their own.
    pub fn shared_client_id(&self) -> Option<u64> {
        effective_discord_application_id(
            self.uses_custom_application_id(),
            &self.discord_application_id,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_settings_json_deserializes_with_claude_code_defaults() {
        let legacy = r#"{
            "idle_enabled": true,
            "idle_threshold_minutes": 10,
            "idle_message": "Away",
            "autostart_enabled": false,
            "debounce_seconds": 15,
            "settle_delay_seconds": 3,
            "priority_mode_enabled": true,
            "global_enabled": true
        }"#;
        let parsed: Settings = serde_json::from_str(legacy).unwrap();
        assert!(parsed.claude_code_enabled);
        assert!(parsed.discord_application_id.is_empty());
        assert!(!parsed.use_custom_discord_application_id);
        assert_eq!(parsed.claude_code_port, DEFAULT_CLAUDE_CODE_PORT);
        assert_eq!(
            parsed.claude_code_timeout_minutes,
            DEFAULT_CLAUDE_CODE_TIMEOUT_MINUTES
        );
        assert!(parsed.claude_code_show_chat_title);
        assert!(!parsed.share_window_titles);
        assert!(parsed.let_discord_show_games);
        assert!(parsed.onboarding_completed);
    }

    #[test]
    fn window_titles_are_not_shared_by_default() {
        assert!(!Settings::default().share_window_titles);
    }

    #[test]
    fn new_settings_start_with_onboarding_incomplete() {
        assert!(!Settings::default().onboarding_completed);
        assert!(!Settings::when_none_saved(false).onboarding_completed);
    }

    #[test]
    fn a_saved_app_list_without_settings_is_not_a_new_user() {
        assert!(Settings::when_none_saved(true).onboarding_completed);
    }
}
