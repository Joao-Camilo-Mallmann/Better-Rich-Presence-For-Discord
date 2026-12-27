## Context

Checked in `tauri-plugin-store` 2.5.1, the version in `Cargo.lock`:

- Opening a store drops the load error (`let _ = store_inner.load()`), and the store is then empty.
- `reload()` does the same load and returns the error.
- On `RunEvent::Exit` the plugin saves every open store, changed or not. Leaving out the saves at startup is therefore not enough.
- `save()` turns the values into bytes first and writes the file after that.

`settings.json` is opened by the config store and by the store of the dismissed update version.

## Goals / Non-Goals

**Goals:**

- No file that exists but could not be loaded is replaced without a copy.
- The user knows about it and finds the old file.
- A new installation and a normal start stay as they are.

**Non-Goals:**

- Repairing a damaged file, or merging it back.
- Writing files in one step, so that a power cut cannot cut them off. The plugin offers no way to do that.
- A file that is valid JSON but holds a value the app does not understand. The plugin loads it, so the start does not replace the value, but the next save of that part does. For settings that is soon: they count as new, and closing the first-run guide saves them.

## Decisions

### 1. The plugin says whether a file was loaded
`TauriConfigStore::open` calls `reload()` on both files before anything else uses them. A check of our own would need a second parser that agrees with the plugin, and the file could get locked between our check and the plugin's load. The field with the app handle is private, so the store cannot be used without this check.

### 2. Every error is tried again
Twenty times, 100 ms apart. This covers a lock and also a file that another copy of the app is writing at that moment, which looks cut off. Only a file that is really damaged or locked for longer makes the start two seconds slower.

### 3. A damaged file is moved, a locked one is not
A damaged file will not get better, so it is renamed and a new one takes its place. When renaming is refused, it is copied. A locked file is most likely fine: moving it away would lose good settings for no reason, so it stays and is read at the next start.

### 4. Without a copy, every write is refused
The store of that file is replaced by one whose serializer always fails. That stops saves by the user, automatic saves, the save on exit, and the dismissed update version, without a flag that each of them would have to check. Edits then fail with the messages the window already has for that. Keeping the edits in memory was rejected: they would be gone after the restart the notice asks for.

### 5. Numbered names
`settings.unreadable-1.json`, then `-2`. Renaming replaces an existing file, so a fixed name would destroy the first copy at the second failure.

### 6. The window asks for the notice
An event would be sent before the page listens. The texts stay available for as long as the app runs, and the user can close them. Login starts are minimized, and the next start is normal again, so a hidden window would never tell most users: it opens for this one case.

### 7. No first-run guide
Without saved settings, an app list is what tells an existing user from a new one (`first-run-onboarding`). A damaged app list is moved away, and a locked one looks empty, so either file being unreadable counts as an existing installation too. The guide would cover the notice.

### 8. Sharing is off while settings cannot be saved
A change of the settings that cannot be saved is dropped, so a user could not turn Share off until the next start, and the default is on. Without knowing what the user had chosen, the app shows nothing. After damaged settings the switch works, so the default stays.

## Risks / Trade-offs

- After damaged settings sharing is on, and with the default app list apps the user had hidden are shown. The app did this before as well; the notice now makes it visible. Whether it should start with sharing off there too is a product decision and not part of this change.
- After damaged settings the Claude Code hooks carry the old token. Settings shows them as outdated, and connecting again fixes it.
- The window stands still for two seconds per file while it is tried again.
