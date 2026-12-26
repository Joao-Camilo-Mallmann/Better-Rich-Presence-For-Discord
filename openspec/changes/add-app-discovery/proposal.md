# Proposal

## Why

"Add app" lists only programs that are running, so a user has to start an app before adding it. A contributor proposed one list of installed and running apps with search and filters. This change delivers that proposal with one new source per operating system.

It is the last of four changes (roadmap in `fix-app-identity`).

## What Changes

- Find installed apps: the shell's AppsFolder on Windows, `.desktop` entries on Linux.
- Merge installed and running apps into one list without duplicates. An app is offered before it runs only when its executable name can be trusted, because rules match on that name.
- Turn the picker into an app picker: running apps appear at once, installed ones follow; search and three filters (All, Running, Installed).
- Add the command `discover_applications`. `get_running_processes` keeps its shape but returns catalog names, and names browser forks such as Helium as themselves.

Not in this change: Store (UWP) apps, games started by launcher links, version or uninstall data, reading the Windows registry, a list saved on disk.

## Capabilities

### New Capabilities
- `app-discovery`: Which installed and running apps are found, how they are merged, and what stays private.

### Modified Capabilities
- `main-window`: The app picker lists installed apps too and gets filters.
- `linux-activity-detection`: The running-process list names browser forks as themselves.

## Impact

- **Backend**: `domain/discovery.rs` (pure merge), `infrastructure/installed_apps/{windows,linux}.rs`, one command.
- **Frontend**: `ProcessPicker.tsx` becomes `AppPicker.tsx`.
- **Dependencies**: two more features of the `windows` crate (`Win32_System_Com`, `Win32_UI_Shell`). None on Linux.
- **Saved data**: none.
- **Privacy**: executable paths, launch arguments and platform ids stay in the backend and out of the logs.
