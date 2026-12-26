# Proposal

## Why

"Add app" is hard to use because most of what it lists is not an app. On a normal Windows computer 135 different programs were running and only 5 of them were apps a person would pick. The rest were system services, driver helpers and update agents. The current filter is a short list of names, which can never keep up with what vendors install.

## What Changes

- **Windows:** a running program is listed only when the catalog knows it, or when it has a window of its own. A part of Windows, such as Explorer, is listed while its window is open. The list of names to hide is removed.
- **Linux:** services that systemd runs as part of the desktop session or as background work are left out, in addition to the names already hidden. Everything else stays.
- Installed apps are not affected. They are listed whether they run or not.

Not in this change: the picker's screen, the list of installed apps, the catalog, and how the focused app is detected.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `app-discovery`: which running programs count as apps. The capability is introduced by `add-app-discovery`, which must be archived before this change.

## Impact

- **Backend:** `src-tauri/src/infrastructure/processes.rs`, and one more feature of the `windows` crate (`Win32_Graphics_Dwm`), which tells whether Windows keeps a window from the screen. `running_programs` keeps its signature.
- **Frontend and payloads:** none.
- **Dependencies, network and permissions:** none added.
- **Privacy:** the check asks Windows whether a window has a title, and never reads the title. Paths and cgroup names stay in the adapter and out of the log.
- **Other systems:** outside Windows and Linux, where activity detection is not supported either, the list of running programs is now empty.
- **Users:** a portable program that is not in the catalog and has no window is no longer offered while it runs. An app that is not in the catalog and sits only in the tray is still offered when it is installed, but not marked as running.
