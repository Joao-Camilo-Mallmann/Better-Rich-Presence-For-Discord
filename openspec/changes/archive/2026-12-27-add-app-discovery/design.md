# Design

## Context

Starts after `simplify-presence-engine` is merged. It builds on the one-owner catalog and the matcher from `fix-app-identity`.

Measured on one Windows 11 computer, without administrator rights:

| Source | Result |
|---|---|
| AppsFolder, desktop apps | 101 entries with an `.exe` target, 66 distinct names after removing uninstallers and hosts; 0.6 to 1.2 s, 2.1 s under load |
| Start Menu shortcuts | No name that AppsFolder does not have |
| App Paths and Uninstall keys together | Miss 62 of the 87 names AppsFolder gives with packaged apps; add 33, one of them in the catalog |
| Store (UWP) apps | 19 entries, none in the catalog; their window belongs to a host process, so a rule would not match |

A second run on the same computer gave the same 101 targets, with no `Update.exe` or `*_proxy.exe` among them, so the rules for those two come from documentation and need the check in task 1.3.

Linux was researched from documentation and source code, not measured.

## Goals / Non-Goals

**Goals:** add an app without starting it; never show a wrong name; running apps visible without waiting.

**Non-Goals:** a complete list of installed software.

## Decisions

### 1. Flow

```mermaid
sequenceDiagram
  actor User
  participant UI as App picker
  participant C as Commands
  participant OS as Windows or Linux source
  participant M as domain/discovery
  User->>UI: Add app
  UI->>C: get_running_processes()
  C-->>UI: running apps, shown at once
  UI->>C: discover_applications()
  C->>OS: installed apps, on their own thread
  C->>OS: running processes
  C->>M: merge(installed, running, catalog)
  M-->>C: one list
  C-->>UI: full list replaces the first
  User->>UI: pick an app
  UI->>C: add_app_rule(rule)
```

The merge exists once, in the backend. `discover_applications` returns `{ apps: { process_name, display_name, installed, running }[], installed_error: string | null }`, so a failure can still deliver the running apps.

`get_running_processes` keeps its name and its two fields and returns the same items as the new command, so it also has the two flags. Its names improve: known programs get their catalog name, and a browser fork is reported under its own id (`helium` instead of `chrome.exe`). A rule for Helium, Opera GX or Tor Browser can then be added from the picker, which is not possible today. Both commands use the same merge: `get_running_processes` is `merge` without installed apps. Entries therefore keep their names and do not jump when the full list arrives.

"Installed only", "running only" and "both" from the state diagram are these two flags; nothing is stored.

### 2. Which executable name

| App | `process_name` offered |
|---|---|
| Windows shortcut to an `.exe` | File name of the target |
| Windows shortcut to `Update.exe --processStart X.exe` | `X.exe` |
| Windows shortcut to another `Update.exe` or to a `*_proxy.exe` (installed web app) | Not offered |
| Browser fork, on both systems | Its catalog id, found from the path before the path is dropped |
| Linux native program | File name of the resolved `Exec` program |
| Linux launch script the catalog knows (`google-chrome-stable`) | The script's name: one rule covers every executable of a catalog entry |
| Flatpak | The `--command` name if the catalog has it, else not offered until it runs |
| Snap | The app's command name; one of several commands (`libreoffice.writer`) only if the catalog has it |
| Other script, interpreter or wrapper, and terminal programs | Not offered until it runs |

Uninstallers, installers, interpreters started with arguments, and programs in the Windows folder that the catalog does not know are left out.

**Linux entries are read by our own small reader, not by `gio`.** `gio` 0.22, the version Tauri uses, no longer contains `DesktopAppInfo`; the raw `Exec` text would need one more package. The format is simple, a pure reader is tested on every system, and no dependency is added. It takes the first file for each desktop id (the user's folder, then the system's, then the Flatpak and Snap exports) and honors `Hidden`, `NoDisplay`, `OnlyShowIn`, `NotShowIn` and `TryExec`. Names are not translated.

The window class and the Flatpak app id are not used as names: a rule on them would match only while the app has focus, and they are platform ids, which decision 4 keeps in the backend.

All names are returned in lowercase, as the process list does today.

### 3. Merge and name

0. Browser forks are already resolved, so Chrome and Helium stay two entries.
1. Same normalized name: one entry, because a rule stores only the name.
2. Same catalog entry: one entry. The running name wins, then the first executable in the catalog that was found.
3. Display name: the catalog's, else the installed name, else the process name formatted as today (`my-tool` becomes `My Tool`).

The proposal's order "platform id, then path, then name" is not used to attach a catalog entry, because `apps.json` has neither ids nor paths.

### 4. Privacy

Shortcut targets can contain the user name, and arguments can contain addresses or profile names. The adapters return only the executable name and display name. Logs hold counts only. Errors sent to the frontend have a fixed text. The list is not cached or sent anywhere.

### 5. Failure

If finding installed apps fails or takes longer than 10 seconds, `installed_error` holds a fixed text, the picker keeps the running apps and shows it. The limit does not stop the thread, so only one search runs at a time: a second request waits for the running one instead of starting another.

## Risks / Trade-offs

- [The shortcut starts a launcher and the app runs under another name] The rule would not match. The running app can still be added; the catalog's extra executables cover known cases.
- [COM on a shared thread] The Windows source starts its own `std::thread`, initializes COM there and releases it before the thread ends. Tokio's shared blocking threads are not used.
- [Too few `windows` features] Checked by compiling and running a small program with `windows` 0.59: `Win32_System_Com` and `Win32_UI_Shell` are enough to read names, targets and arguments. The two property keys are defined in our code.

## Later, if wanted

Packaged Windows apps (21 more names, 3 in the catalog, about 1.5 s more) and a stored executable list for programs outside the catalog.
