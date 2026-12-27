//! Saved files that cannot be read at startup, with the real store plugin in a
//! mock app whose data folder is a temporary one.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};
use tauri::{App, Manager, RunEvent, WebviewWindowBuilder};

use super::*;
use crate::infrastructure::catalog::load_catalog;

/// A data folder of its own for each test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "better-rpc-store-test-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// With the files of someone who already changed settings and the app list.
    fn in_use() -> Self {
        let folder = Self::new();
        let app = start(&folder);
        let settings = Settings {
            idle_message: "Out for lunch".into(),
            onboarding_completed: true,
            ..Default::default()
        };
        app.store.save_settings(&settings).unwrap();
        let mut rules = app.rules.clone();
        rules.push(AppRule::new("mine.exe", "Mine", "", "", "auto"));
        app.store.save_rules(&rules).unwrap();
        app.close();
        folder
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap()
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.0.join(file), text).unwrap();
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Started {
    app: App<MockRuntime>,
    store: TauriConfigStore<MockRuntime>,
    settings: Settings,
    rules: Vec<AppRule>,
}

/// Loads what was saved the way `start` in `lib.rs` does.
fn start(folder: &Folder) -> Started {
    let mut context = mock_context(noop_assets());
    // An absolute path replaces the system's data folder.
    context.config_mut().identifier = folder.0.to_str().unwrap().into();
    let app = mock_builder()
        .plugin(tauri_plugin_store::Builder::new().build())
        .build(context)
        .unwrap();
    // The real files of whoever runs the tests are never opened.
    assert_eq!(app.path().app_data_dir().unwrap(), folder.0);

    let store = TauriConfigStore::open(app.handle().clone());
    let settings = crate::load_settings(&store);
    let rules = crate::load_rules(&store, &load_catalog());
    crate::load_hook_token(&store);
    Started {
        app,
        store,
        settings,
        rules,
    }
}

impl Started {
    fn has_own_settings(&self) -> bool {
        self.settings.idle_message == "Out for lunch"
    }

    fn has_own_rules(&self) -> bool {
        self.rules
            .iter()
            .any(|rule| rule.process_name == "mine.exe")
    }

    /// Closes the app with the real exit event, on which the plugin saves.
    fn close(self) {
        let window = WebviewWindowBuilder::new(&self.app, "main", Default::default())
            .build()
            .unwrap();
        self.app.run_return(move |_, event| {
            // The mock forgets a window that is destroyed before it runs.
            if let RunEvent::Ready = event {
                window.destroy().unwrap();
            }
        });
    }
}

/// Keeps a file from being read until it is dropped, like a backup does.
#[cfg(windows)]
fn lock(path: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(path)
        .unwrap()
}

#[cfg(unix)]
struct Locked(PathBuf);

#[cfg(unix)]
fn lock(path: &Path) -> Locked {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o200)).unwrap();
    Locked(path.to_path_buf())
}

#[cfg(unix)]
impl Drop for Locked {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

/// Starts with `text` in `file`, and expects it in a copy the user is told about.
fn a_copy_is_kept(file: &str, text: &str) {
    let folder = Folder::in_use();
    folder.write(file, text);
    let copy = file.replace(".json", ".unreadable-1.json");

    let app = start(&folder);
    let notices = app.store.notices();
    app.close();
    assert!(folder.files().contains(&copy), "{:?}", folder.files());
    assert_eq!(folder.read(&copy), text);
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains(folder.0.join(&copy).to_str().unwrap()));

    // The other file was not touched, and the next start is a normal one.
    let app = start(&folder);
    assert!(app.store.notices().is_empty());
    assert_eq!(app.has_own_settings(), file == "rules.json");
    assert_eq!(app.has_own_rules(), file == "settings.json");
    assert!(app.settings.onboarding_completed);
    app.close();
    assert_eq!(folder.files().len(), 3);
}

#[test]
fn damaged_settings_are_kept() {
    a_copy_is_kept("settings.json", "{ \"config\": oops }");
}

#[test]
fn a_damaged_app_list_is_kept() {
    a_copy_is_kept("rules.json", "{ \"app_rules\": oops }");
}

#[test]
fn settings_that_are_cut_off_are_kept() {
    a_copy_is_kept("settings.json", "{\n  \"config\": {\n    \"idle_mess");
}

#[test]
fn an_app_list_that_is_cut_off_is_kept() {
    a_copy_is_kept("rules.json", "{\n  \"app_rules\": [\n    {");
}

#[test]
fn empty_settings_are_kept() {
    a_copy_is_kept("settings.json", "");
}

#[test]
fn an_empty_app_list_is_kept() {
    a_copy_is_kept("rules.json", "");
}

/// Starts while `file` cannot be read, and expects it unchanged after the app closed.
fn a_locked_file_is_left_alone(file: &str) {
    let folder = Folder::in_use();
    let before = folder.read(file);

    let locked = lock(&folder.0.join(file));
    let app = start(&folder);
    // Free again while the app runs: from here on it could be written.
    drop(locked);
    let notices = app.store.notices();
    let settings_saved = app.store.save_settings(&app.settings).is_ok();
    let rules_saved = app.store.save_rules(&app.rules).is_ok();
    let guide_done = app.settings.onboarding_completed;
    let sharing = app.settings.global_enabled;
    app.close();
    assert_eq!(folder.read(file), before);
    assert_eq!(folder.files(), ["rules.json", "settings.json"]);
    // The other file can be saved. The user hears that this one cannot.
    assert_eq!(settings_saved, file == "rules.json");
    assert_eq!(rules_saved, file == "settings.json");
    assert!(guide_done);
    // Share could not be turned off while the settings cannot be saved.
    assert_eq!(sharing, file == "rules.json");
    assert_eq!(notices[0].contains("Sharing is off"), !sharing);
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("open the app again"));

    let app = start(&folder);
    assert!(app.store.notices().is_empty());
    assert!(app.has_own_settings() && app.has_own_rules());
}

#[test]
fn locked_settings_are_left_alone() {
    a_locked_file_is_left_alone("settings.json");
}

#[test]
fn a_locked_app_list_is_left_alone() {
    a_locked_file_is_left_alone("rules.json");
}

#[test]
fn a_file_that_is_locked_for_a_moment_is_read() {
    let folder = Folder::in_use();
    let locked = ["settings.json", "rules.json"].map(|file| lock(&folder.0.join(file)));
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        drop(locked);
    });
    let app = start(&folder);
    release.join().unwrap();
    assert!(app.store.notices().is_empty());
    assert!(app.has_own_settings() && app.has_own_rules());
}

#[test]
fn an_earlier_copy_is_not_replaced() {
    let folder = Folder::new();
    for text in ["first", "second"] {
        folder.write("rules.json", text);
        start(&folder).close();
    }
    assert_eq!(folder.read("rules.unreadable-1.json"), "first");
    assert_eq!(folder.read("rules.unreadable-2.json"), "second");
}

/// 1.1.1 saved no settings until one was changed, only the token next to them.
#[test]
fn a_damaged_app_list_without_settings_is_not_a_new_user() {
    let folder = Folder::new();
    folder.write("settings.json", "{}");
    folder.write("rules.json", "damaged");
    for notices in [1, 0] {
        let app = start(&folder);
        assert_eq!(app.store.notices().len(), notices);
        assert!(app.settings.onboarding_completed);
        app.close();
    }
}

#[test]
fn both_files_damaged_is_not_a_new_user() {
    let folder = Folder::new();
    folder.write("settings.json", "damaged");
    folder.write("rules.json", "damaged");
    for notices in [2, 0] {
        let app = start(&folder);
        assert_eq!(app.store.notices().len(), notices);
        assert!(app.settings.onboarding_completed);
        assert!(app.settings.global_enabled);
        app.close();
    }
}

/// Windows refuses to rename a file that another program has open for reading.
#[cfg(windows)]
#[test]
fn a_damaged_file_that_cannot_be_moved_is_copied() {
    use std::os::windows::fs::OpenOptionsExt;
    let folder = Folder::new();
    folder.write("rules.json", "damaged");
    let only_reading = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(folder.0.join("rules.json"))
        .unwrap();
    let app = start(&folder);
    drop(only_reading);
    app.close();
    assert_eq!(folder.read("rules.unreadable-1.json"), "damaged");
    let app = start(&folder);
    assert!(app.store.notices().is_empty());
    assert!(!app.rules.is_empty());
}

#[test]
fn a_new_installation_starts_with_the_defaults_and_the_guide() {
    let folder = Folder::new();
    let app = start(&folder);
    assert!(app.store.notices().is_empty());
    assert!(!app.settings.onboarding_completed);
    assert!(!app.rules.is_empty());
    app.close();
    assert_eq!(folder.files(), ["rules.json", "settings.json"]);
}

#[test]
fn a_normal_start_changes_nothing() {
    let folder = Folder::in_use();
    let before = ["settings.json", "rules.json"].map(|file| folder.read(file));
    let app = start(&folder);
    assert!(app.store.notices().is_empty());
    assert!(app.has_own_settings() && app.has_own_rules());
    app.close();
    let parsed = |text: &String| serde_json::from_str::<serde_json::Value>(text).unwrap();
    let after = ["settings.json", "rules.json"].map(|file| folder.read(file));
    assert_eq!(after.each_ref().map(parsed), before.each_ref().map(parsed));
}
