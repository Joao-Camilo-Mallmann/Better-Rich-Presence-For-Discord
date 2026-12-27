//! Tests of the shared state, and the fakes other tests use to build one.

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use super::*;
use crate::application::discord::discord_channel;
use crate::application::rules;

/// Records what the window and the tray would show.
#[derive(Default)]
pub(crate) struct RecordingUi(pub Mutex<Vec<UiEvent>>);

impl UiNotifier for RecordingUi {
    fn notify(&self, event: UiEvent) {
        self.0.lock().unwrap().push(event);
    }
}

/// Remembers what was saved last.
#[derive(Default)]
pub(crate) struct MemoryStore {
    pub rules: Mutex<Option<Vec<String>>>,
    pub settings: Mutex<Option<Settings>>,
    /// Makes saving fail, like a full disk.
    pub fails: std::sync::atomic::AtomicBool,
}

impl ConfigStore for MemoryStore {
    fn save_rules(&self, rules: &[AppRule]) -> Result<(), AppError> {
        if self.fails.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(AppError::System("disk full".into()));
        }
        let names = rules.iter().map(|r| r.process_name.clone()).collect();
        *self.rules.lock().unwrap() = Some(names);
        Ok(())
    }

    fn save_settings(&self, settings: &Settings) -> Result<(), AppError> {
        if self.fails.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(AppError::System("disk full".into()));
        }
        *self.settings.lock().unwrap() = Some(settings.clone());
        Ok(())
    }
}

pub(crate) struct Fixture {
    pub state: AppState,
    pub ui: Arc<RecordingUi>,
    pub store: Arc<MemoryStore>,
    pub discord: Receiver<EngineCommand>,
    pub connected: Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) fn fixture(rules: Vec<AppRule>, settings: Settings) -> Fixture {
    let (handle, link) = discord_channel();
    let ui = Arc::new(RecordingUi::default());
    let store = Arc::new(MemoryStore::default());
    Fixture {
        state: AppState::new(rules, settings, handle, ui.clone(), store.clone()),
        ui,
        store,
        discord: link.commands,
        connected: link.connected,
    }
}

fn rule(name: &str) -> AppRule {
    AppRule::new(name, name, "", "", "auto")
}

fn presence(app: &str) -> PresenceData {
    PresenceData {
        large_text: app.to_string(),
        ..PresenceData::default_at(0)
    }
}

/// The user's own Application ID, so sending does not depend on the build.
fn own_id() -> Settings {
    Settings {
        use_custom_discord_application_id: true,
        discord_application_id: "1".repeat(18),
        ..Default::default()
    }
}

#[test]
fn rule_edits_are_saved_only_when_something_changed() {
    let f = fixture(vec![rule("code.exe")], Settings::default());
    f.state
        .edit_rules(|list| rules::add(list, rule("code.exe")))
        .unwrap();
    assert!(f.store.rules.lock().unwrap().is_none());

    f.state
        .edit_rules(|list| rules::add(list, rule("firefox.exe")))
        .unwrap();
    assert_eq!(
        f.store.rules.lock().unwrap().as_deref(),
        Some(["code.exe".to_string(), "firefox.exe".to_string()].as_slice())
    );
    assert_eq!(f.state.rules().len(), 2);
}

#[test]
fn an_edit_that_cannot_be_saved_changes_nothing() {
    let f = fixture(vec![rule("code.exe")], Settings::default());
    let add = || {
        f.state
            .edit_rules(|list| rules::add(list, rule("firefox.exe")))
    };
    f.store
        .fails
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(add().is_err());
    assert_eq!(f.state.rules().len(), 1);
    // So trying again adds and saves it, instead of finding it there.
    f.store
        .fails
        .store(false, std::sync::atomic::Ordering::Relaxed);
    add().unwrap();
    let saved = f.store.rules.lock().unwrap().clone().unwrap();
    assert_eq!(saved, ["code.exe", "firefox.exe"]);
}

#[test]
fn settings_are_saved_and_announced() {
    let f = fixture(Vec::new(), Settings::default());
    let next = Settings {
        idle_message: "Lunch".to_string(),
        ..Settings::default()
    };
    f.state.update_settings(next).unwrap();
    assert_eq!(f.state.settings().idle_message, "Lunch");
    let saved = f.store.settings.lock().unwrap().clone().unwrap();
    assert_eq!(saved.idle_message, "Lunch");
    let events = f.ui.0.lock().unwrap();
    assert!(matches!(events[0], UiEvent::SettingsUpdated(_)));
    assert!(matches!(events[1], UiEvent::Tray(_)));
}

#[test]
fn an_invalid_application_id_is_refused_and_not_saved() {
    let f = fixture(Vec::new(), Settings::default());
    let next = Settings {
        use_custom_discord_application_id: true,
        discord_application_id: "12a".to_string(),
        ..Settings::default()
    };
    assert!(f.state.update_settings(next).is_err());
    assert!(f.store.settings.lock().unwrap().is_none());
    assert!(!f.state.settings().use_custom_discord_application_id);
}

#[test]
fn nothing_is_sent_while_sharing_is_off() {
    let f = fixture(Vec::new(), own_id());
    assert!(f.state.send_presence(7, &presence("Firefox")));
    assert!(f.state.is_sent());
    assert_eq!(
        f.discord.try_recv(),
        Ok(EngineCommand::SetActivity {
            client_id: 7,
            data: presence("Firefox")
        })
    );

    let off = Settings {
        global_enabled: false,
        ..own_id()
    };
    f.state.update_settings(off).unwrap();
    assert_eq!(f.discord.try_recv(), Ok(EngineCommand::ClearActivity));
    assert!(!f.state.is_sent());
    assert!(!f.state.send_presence(7, &presence("GIMP")));
    assert!(f.discord.try_recv().is_err());

    // The engine sends again; it knows what may be shown.
    f.state.update_settings(own_id()).unwrap();
    assert!(f.discord.try_recv().is_err());
    assert!(!f.state.is_sent());
}

#[test]
fn sharing_that_could_not_be_saved_as_off_can_be_turned_off_again() {
    let f = fixture(Vec::new(), own_id());
    assert!(f.state.send_presence(7, &presence("Firefox")));
    f.discord.try_recv().unwrap();
    let off = Settings {
        global_enabled: false,
        ..own_id()
    };

    f.store
        .fails
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(f.state.update_settings(off.clone()).is_err());
    // Nothing changed: sharing is on, and Discord still has the presence.
    assert!(f.state.settings().global_enabled);
    assert!(f.state.is_sent());
    assert!(f.discord.try_recv().is_err());

    f.store
        .fails
        .store(false, std::sync::atomic::Ordering::Relaxed);
    f.state.update_settings(off).unwrap();
    assert_eq!(f.discord.try_recv(), Ok(EngineCommand::ClearActivity));
    assert!(!f.state.is_sent());
}

#[test]
fn a_connection_change_is_reported_once() {
    use std::sync::atomic::Ordering;

    let f = fixture(Vec::new(), Settings::default());
    assert!(!f
        .state
        .set_connection(f.state.discord.is_connected(), false));
    f.connected.store(true, Ordering::Release);
    assert!(f
        .state
        .set_connection(f.state.discord.is_connected(), false));
    assert!(!f.state.set_connection(true, false));
    assert_eq!(f.state.connection().state, PresenceState::Connected);
}

#[test]
fn discord_events_update_the_user_and_the_window() {
    let f = fixture(Vec::new(), Settings::default());
    let user = DiscordUser {
        id: "1".to_string(),
        username: "someone".to_string(),
        avatar_url: String::new(),
    };
    f.state.on_discord_event(DiscordEvent::Ready(user.clone()));
    assert_eq!(f.state.discord_user(), Some(user));
    f.state.on_discord_event(DiscordEvent::Lost);
    assert_eq!(f.state.discord_user(), None);
    let events = f.ui.0.lock().unwrap();
    assert!(matches!(events[0], UiEvent::DiscordUser(Some(_))));
    assert!(matches!(events[1], UiEvent::DiscordUser(None)));
}

#[test]
fn an_unchanged_presence_is_not_announced_again() {
    let f = fixture(Vec::new(), own_id());
    f.state.set_presence(Some(&presence("Firefox")));
    f.state.set_presence(Some(&presence("Firefox")));
    assert_eq!(f.ui.0.lock().unwrap().len(), 1);
    assert_eq!(f.state.presence(), Some(presence("Firefox")));
}

#[test]
fn session_changes_are_reported_once_and_keep_the_listener_status() {
    let f = fixture(Vec::new(), Settings::default());
    f.state.set_claude_listener(47_000, true, None);
    let sessions = ClaudeSessions {
        active_sessions: 1,
        active_project: Some("app".to_string()),
        ..Default::default()
    };
    assert!(f.state.set_claude_sessions(sessions.clone()));
    assert!(!f.state.set_claude_sessions(sessions));
    let status = f.state.claude_code();
    assert!(status.server_listening);
    assert_eq!(status.active_project.as_deref(), Some("app"));
}

/// Turning sharing on shows nothing in the tray that Discord was not given yet.
#[test]
fn the_tray_waits_until_the_presence_was_sent() {
    let off = Settings {
        global_enabled: false,
        ..Settings::default()
    };
    let f = fixture(vec![], off.clone());
    let presence = PresenceData {
        details: "Secret project".into(),
        ..PresenceData::default_at(1)
    };
    let rows = || match f.ui.0.lock().unwrap().last() {
        Some(UiEvent::Tray(snapshot)) => snapshot.rows.clone(),
        other => panic!("{other:?}"),
    };
    f.state.set_connection(true, false);
    f.state.set_presence(Some(&presence));
    let on = Settings {
        global_enabled: true,
        ..off
    };
    f.state.update_settings(on).unwrap();
    assert_eq!(rows(), ["Live on Discord"]);

    f.state.send_presence(1, &presence);
    f.state.refresh_tray();
    assert!(rows().contains(&"Secret project".to_string()));
}
