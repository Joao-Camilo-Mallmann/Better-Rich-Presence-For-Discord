//! System tray icon, menu, and live status synchronization.

use crate::application::events::EngineEvent;
use crate::application::state::AppState;
use crate::domain::tray::{format_tray_snapshot, TraySnapshot};
use crate::interface::update::AppUpdateService;
use log::warn;
use std::sync::Mutex;
use tauri::{
    menu::{
        CheckMenuItem, CheckMenuItemBuilder, Menu, MenuBuilder, MenuItem, MenuItemBuilder,
        PredefinedMenuItem,
    },
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tokio::sync::mpsc::Sender;

/// Managed handle to the system tray icon and its mutable menu items.
pub struct TrayController {
    tray: TrayIcon<tauri::Wry>,
    menu: Menu<tauri::Wry>,
    share_item: CheckMenuItem<tauri::Wry>,
    /// Only in the menu while an update is available.
    update_item: MenuItem<tauri::Wry>,
    shown: Mutex<Shown>,
    last_update_label: Mutex<Option<String>>,
}

/// The snapshot on display, with one grey menu item for each of its rows.
#[derive(Default)]
struct Shown {
    snapshot: Option<TraySnapshot>,
    rows: Vec<MenuItem<tauri::Wry>>,
}

/// Where the grey rows start: below Open, Share and a separator.
const FIRST_ROW: usize = 3;

impl TrayController {
    pub fn apply(&self, snapshot: &TraySnapshot) {
        let mut shown = self
            .shown
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if shown.snapshot.as_ref() == Some(snapshot) {
            return;
        }
        let is_complete = self.show_rows(&mut shown.rows, &snapshot.rows).is_ok();
        let _ = self.share_item.set_checked(snapshot.sharing_checked);
        let _ = self.tray.set_tooltip(Some(&snapshot.tooltip));
        // A row that could not be changed is tried again with the next refresh.
        shown.snapshot = is_complete.then(|| snapshot.clone());
    }

    fn show_rows(
        &self,
        items: &mut Vec<MenuItem<tauri::Wry>>,
        rows: &[String],
    ) -> tauri::Result<()> {
        for (index, row) in rows.iter().enumerate() {
            // A single & would underline the next letter instead.
            let text = row.replace('&', "&&");
            if let Some(item) = items.get(index) {
                item.set_text(text)?;
                continue;
            }
            let item = MenuItemBuilder::new(text)
                .enabled(false)
                .build(self.tray.app_handle())?;
            self.menu.insert(&item, FIRST_ROW + index)?;
            items.push(item);
        }
        while let Some(item) = items.get(rows.len()) {
            self.menu.remove(item)?;
            items.remove(rows.len());
        }
        Ok(())
    }

    /// Undoes the check mark the system set on click when the change was not saved.
    fn restore_share(&self, sharing: bool) {
        let _ = self.share_item.set_checked(sharing);
    }

    /// Shows the update item with `label`, or removes it when there is none.
    pub fn show_update(&self, label: Option<String>) {
        let mut last = self
            .last_update_label
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *last == label {
            return;
        }
        match &label {
            Some(text) => {
                let _ = self.update_item.set_text(text);
                if last.is_none() {
                    // Right above Quit.
                    let count = self.menu.items().map_or(1, |items| items.len());
                    let _ = self.menu.insert(&self.update_item, count - 1);
                }
            }
            None => {
                let _ = self.menu.remove(&self.update_item);
            }
        }
        *last = label;
    }
}

/// Unminimizes, shows, and focuses the main window.
pub fn restore_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Builds the system tray icon and registers [`TrayController`] on the app.
pub fn setup_tray(app: &tauri::App, sharing_enabled: bool) -> tauri::Result<()> {
    let initial = format_tray_snapshot(sharing_enabled, false, "Disconnected", None);

    let show_item = MenuItemBuilder::with_id("show", "Open Better Rich Presence").build(app)?;
    let share_item = CheckMenuItemBuilder::with_id("toggle_share", "Share on Discord")
        .checked(initial.sharing_checked)
        .build(app)?;
    let sep_top = PredefinedMenuItem::separator(app)?;
    let update_item = MenuItemBuilder::with_id("update", "Update available").build(app)?;
    let sep_bottom = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&show_item, &share_item, &sep_top, &sep_bottom, &quit_item])
        .build()?;

    let icon = match tauri::image::Image::from_bytes(include_bytes!("../../icons/tray.png")) {
        Ok(img) => img,
        Err(_) => app
            .default_window_icon()
            .expect("default window icon must exist")
            .clone(),
    };

    let tray = TrayIconBuilder::new()
        .icon(icon)
        .tooltip(&initial.tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "quit" => {
                app.exit(0);
            }
            "show" => {
                restore_main_window(app);
            }
            "update" => {
                restore_main_window(app);
                if let Some(updates) = app.try_state::<AppUpdateService>() {
                    updates.reveal();
                }
            }
            "toggle_share" => {
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let Some(state) = app_handle.try_state::<AppState>() else {
                        return;
                    };
                    let mut next = state.settings();
                    next.global_enabled = !next.global_enabled;
                    if let Err(err) = state.update_settings(next) {
                        warn!("Could not save the Share switch: {err}");
                        if let Some(tray) = app_handle.try_state::<TrayController>() {
                            tray.restore_share(state.settings().global_enabled);
                        }
                    } else if let Some(tx) = app_handle.try_state::<Sender<EngineEvent>>() {
                        let _ = tx.send(EngineEvent::ConfigChanged).await;
                    }
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                restore_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    let controller = TrayController {
        tray,
        menu,
        share_item,
        update_item,
        shown: Mutex::default(),
        last_update_label: Mutex::new(None),
    };
    controller.apply(&initial);
    app.manage(controller);

    Ok(())
}
