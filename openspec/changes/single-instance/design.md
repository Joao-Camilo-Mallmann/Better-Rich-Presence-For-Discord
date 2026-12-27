## Context

Nothing in `lib.rs` looks for a running copy. The tray already has `restore_main_window`, which unminimizes, shows and focuses the window, and `domain/startup.rs` already knows the `--minimized` argument.

## Goals / Non-Goals

**Goals:**
- One copy per user session on Windows and Linux.
- The update restart is not turned away by the copy that is closing.
- The app still starts on a Linux system without a D-Bus session.

**Non-Goals:**
- Passing files or links to the running copy.
- One copy for all users of a computer.

## Decisions

### 1. The official plugin instead of own code
`tauri-plugin-single-instance` does this on both systems: a named mutex and a window message on Windows, a name on the D-Bus session bus on Linux. It also gives the running copy the right to come to the front, which Windows otherwise refuses. Own code would need the same calls, `unsafe` on Windows, and a D-Bus client on Linux. Using the port of the Claude Code hooks as the lock was rejected: it is only open while the hooks are connected, and the user can change it.

### 2. Pinned to 2.5.5
Since this version the lock is released in `AppHandle::cleanup_before_exit`. The update restart depends on that (decision 4), so a new version is a decision to test, not something `cargo update` picks up.

### 3. First plugin, no new layer
Plugins are set up in the order they are added, before the window and before `setup`. As the first one it ends the second process before the store, the tray, Discord or the hooks exist. The callback is one condition over two functions that exist, so it stays in the composition root.

### 4. The update restart needs no code
- Windows: before the updater opens the installer it runs `cleanup_before_exit`, which closes the mutex, and then ends the process. The installer starts the new copy afterwards.
- Linux: `request_restart` runs `cleanup_before_exit`, which gives the D-Bus name back, and only then starts the new copy.

### 5. The identifier decides who shares the lock
The plugin names its lock after the `identifier` in `tauri.conf.json`. A development build uses the same one as an installed copy, so the two do not run side by side. A separate identifier for development builds was rejected here: it would also move a developer's settings to a new folder. `--config` with another identifier does it for one run.

## Risks / Trade-offs

- [`bun run tauri dev` shows the installed copy and ends when that one is running] → `CONTRIBUTING.md` says so.
- [No D-Bus session on Linux] → the plugin returns without a lock and the app starts as before, with a second copy possible. Read in the source of 2.5.5 (`platform_impl/linux.rs`), not tried.
- [On Wayland the desktop may refuse to focus a window that is already visible] → the hidden window, the common case, is shown either way. Not tried.
- [In a probe on Windows, 1 of 107 `request_restart` calls left no copy running; the cause was not found] → a start right after it worked, so the lock was free, and the other 106 left one new copy, 46 of them with the CPU fully busy. Only Linux restarts this way; on Windows the installer starts the new copy. Watch for it in task 2.3.
- [A click on the icon while a `--minimized` start is still creating its window is lost] → a second click works. Not worth a queue.
- [On Windows a normal start cannot see a copy that runs as administrator] → a second copy starts, as before.
