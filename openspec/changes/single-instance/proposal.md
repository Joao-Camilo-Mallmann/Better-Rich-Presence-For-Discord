## Why

Closing the window hides the app in the tray. Users who do not see it click the icon again and start a second copy. The second copy has its own tray icon and its own connection to Discord with the same Application ID, and it cannot open the port for the Claude Code hooks. Version 1.1.1 behaves the same.

## What Changes

- Starting the app while it runs shows and focuses the window that is already there, also when it is hidden in the tray or minimized. The second process ends before it creates a window, a tray icon or a connection.
- A second start with `--minimized` (the login entry) ends without showing the window.
- The restart after an in-app update keeps working.
- A development build and an installed copy no longer run side by side, because both use the identifier `better-rich-presence`. They already shared their settings. `CONTRIBUTING.md` says how to run them together.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `system-tray-and-autostart`: adds the requirement that one copy of the app runs per user session.

## Impact

- `src-tauri/src/lib.rs`: one plugin, registered before the others.
- New dependency: `tauri-plugin-single-instance`, pinned to `=2.5.5`. The reason is in `design.md`. On Linux it brings `zbus`, a D-Bus client written in Rust, so the packages need no new system library.
- No new Tauri permission: the plugin has no commands for the frontend.
- `CONTRIBUTING.md`: running a development build next to an installed copy.
