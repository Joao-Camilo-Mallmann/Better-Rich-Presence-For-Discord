## Why

The app can lose the user's settings and app list when it starts. `tauri-plugin-store` ignores a file it cannot read: `settings.json` or `rules.json` then looks empty, the app saves the default app list and a new Claude Code token over it, and the plugin writes both files once more when the app closes. A file is unreadable when an antivirus or a backup has it open, or when it is empty, cut off or not valid JSON, for example after a power cut. Version 1.1.1 does the same.

## What Changes

- A file that cannot be read is tried again for two seconds, so a short lock changes nothing.
- A damaged file is kept under another name next to the original (`settings.unreadable-1.json`) before a new one is written. An earlier copy is never replaced.
- A file that stays locked, or that cannot be kept under another name, is left as it is. Nothing is written to it until the next start, also not when the app closes.
- The window says in plain words which file could not be read and where the old one is. It opens for that also when the app starts minimized. The log gets file names only, no folders.
- Someone whose settings or app list could not be read does not get the first-run guide.
- While the settings file is left as it is, sharing is off: the Share switch could not be saved, so it could not be turned off either.

## Capabilities

### New Capabilities

- `saved-files`: what happens to the saved settings and app list when they cannot be read.

### Modified Capabilities

- `system-tray-and-autostart`: a minimized start on Windows opens the window when a saved file could not be read.
- `linux-packaging`: the same on Linux.

## Impact

- **Backend:** `infrastructure/store.rs`, `lib.rs`, `interface/commands/system.rs`. New read-only command `get_startup_notices`, which returns a list of texts.
- **Frontend:** `App.tsx`.
- **Dependencies:** none for the app. The tests use Tauri's own `test` feature.
- **Network, permissions, saved format:** no change.
