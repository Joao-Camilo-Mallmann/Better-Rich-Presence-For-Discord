## Why

The tray menu starts with one line such as "Status: Live on Discord" or "Showing: Visual Studio Code", so it does not tell what friends really see. The maintainer asked for a cleaner menu with a preview: actions on top, information in grey in the middle, Quit at the bottom.

## What Changes

- The menu has three groups: **Open Better Rich Presence** and **Share on Discord**; the state and, below it, the lines friends see, in grey; **Update available** (only when there is one) and **Quit**.
- The lines are the same as on Discord. They are left out while friends see nothing: sharing off, a game running, Discord not connected, or no app shown.
- The words "Status:" and "Showing:" are gone.
- When the Share switch in the menu cannot be saved, its check mark goes back. Before, it could show a state that was not true.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `system-tray-and-autostart`: the order of the menu, the preview lines, and a Share change that cannot be saved.

## Impact

- **Backend:** `domain/tray.rs` (what is shown), `interface/tray.rs` (the menu), `application/state.rs` (passes the presence).
- **Privacy:** the lines come from the presence that was already prepared for Discord, so titles went through `publishable_title`. The menu shows nothing that Discord does not.
- No new dependency, permission, request or setting.
