## Context

Connect (`connect_claude_code`) calls `install_hooks_at`, which writes one entry per event into Claude Code's user settings (`$CLAUDE_CONFIG_DIR/settings.json` or `~/.claude/settings.json`) for 11 events:

```json
{ "type": "http", "url": "http://127.0.0.1:47892/hooks/claude-code?token=<token>", "timeout": 2 }
```

Claude Code POSTs the whole hook payload to that URL. Depending on the event, the payload holds the full prompt (`UserPromptSubmit`), the tool input (`PreToolUse`: shell commands, file contents for `Write` and `Edit`) and the tool output (`PostToolUse`). The token is a per-install value stored in the app's settings store (`claude_code_hook_token`) and copied into every URL.

The entries are removed only by `disconnect_claude_code` (`remove_hooks_at`). The other ways the integration can stop all leave them in place:

| Event | Code path today | Hooks in `settings.json` |
|---|---|---|
| Quit from the tray | `app.exit(0)` → `RunEvent::Exit` disconnects Discord only | stay |
| Integration switched off | `update_settings` → `sync_claude_server(false)` stops the listener only | stay |
| Crash, kill, OS shutdown or logoff | no handler | stay |
| Uninstall | NSIS uninstaller has no hook | stay |

Connection failures are non-blocking errors for Claude Code, so it keeps posting on every event. Each payload goes to whatever process holds `127.0.0.1:47892`. Loopback ports are shared by every OS user on the machine, so that can be another user's process, a WSL or Docker port forward, or an unrelated server that logs requests (the URL in its access log carries the token).

The receiver (`services/claude_code_server.rs`) was reviewed and is sound. The problem is the client side: who Claude Code sends to, and for how long.

Facts this design relies on, from the Claude Code hooks and settings documentation (`code.claude.com/docs/en/hooks`, `/settings`):

- Claude Code watches its settings files and applies hook edits to running sessions. Removing or rewriting an entry takes effect without a restart, and it fires `ConfigChange`.
- Command hooks have an exec form. When `args` is present, `command` "is resolved as an executable and spawned directly with `args` as the argument vector, with no shell involved", on every platform. Absolute paths with spaces are valid. On Windows, `command` must be a real `.exe`.
- A command that cannot start (for example a missing executable) is a non-blocking error unless the entry sets `onFailure: "block"`.
- Exit code 2 from a `PreToolUse` command hook blocks the tool call. Stdout from a `UserPromptSubmit` hook is added to Claude's context.
- `async: true` exists for command hooks, but the docs give no ordering guarantee between consecutive async hooks, and Claude Code still parses their stdout.
- There is no per-entry disable switch. The only way to turn off one hook is to delete it.

Facts from the bundled Tauri CLI 2.12.6 NSIS template:

- `bundle.windows.nsis.installerHooks` accepts a `.nsh` file with `NSIS_HOOK_PREUNINSTALL`.
- `un.onInit` sets `$UpdateMode` when the uninstaller gets `/UPDATE`. An update passes `/UPDATE` when it runs the previous version's uninstaller.
- `Section Uninstall` inserts `NSIS_HOOK_PREUNINSTALL` before `CheckIfAppIsRunning` and before any file is deleted.

## Goals / Non-Goals

**Goals:**

- No hook payload leaves the Claude Code process tree unless this user's Better Rich Presence is running with the integration on. This must hold after a normal quit, after the integration is switched off, after a crash, kill or OS shutdown, and after an uninstall.
- What does leave is limited to the fields the presence uses.
- The token never appears in a URL or in Claude Code's settings, and a token from an earlier run is useless.
- Uninstalling on Windows leaves no Better RPC entries in Claude Code's settings. Updating keeps them.
- Existing installs move to the new hook form without the user doing anything.

**Non-Goals:**

- macOS. It is not a release target.
- Using `SessionStart`, which command hooks make possible. That is a feature, not part of this fix.
- Replacing the loopback TCP receiver with named pipes or Unix sockets (see decision 4).
- A single-instance plugin, or focusing the existing window on a second launch.
- Packaging the integration as a Claude Code plugin.
- Cleanup from Linux package scripts (see decision 9).

## Decisions

### 1. Keep the hooks installed between runs and make them fail closed

The hooks stay in `settings.json` from Connect to Disconnect, or to uninstall on Windows. Whether a payload is sent is decided at run time by a relay (decision 2), which sends only to a live instance of the app (decision 4).

| App state | Hooks in `settings.json` | Lock | Endpoint file | Relay |
|---|---|---|---|---|
| Running, integration on | yes | held | present | forwards the minimised payload |
| Running, integration off | yes | held | absent | discards |
| Quit from the tray | yes | released | deleted | discards |
| Crash, kill, OS shutdown | yes | released by the OS | stale | discards (lock is free) |
| Second instance started | yes | not acquired by it | owned by the first instance | serves the first instance only |
| Updated by the in-app updater | yes (uninstall hook skipped) | released, then taken by the new version | rewritten | forwards after the new version starts |
| Uninstalled on Windows | removed by the uninstaller | — | — | not invoked |
| Uninstalled on Linux, or Windows cleanup failed | yes | — | — | cannot start: non-blocking error, nothing sent |
| Disconnected | removed | held | absent | not invoked |

**Alternatives considered:**

- **Install the HTTP hooks at start, remove them on `RunEvent::Exit` and when switched off.** Claude Code's file watcher would make removal effective for running sessions, so this works for a quit from the tray. But it does nothing for a crash, a kill or an uninstall. A tray app is usually stopped by an OS shutdown or logoff, and this design must not depend on `RunEvent::Exit` being delivered then. The app would also rewrite the user's `settings.json` twice per run, racing the user's own edits and firing `ConfigChange` in every open session. And the fixed, shared port would stay. Rejected as the main mechanism.
- **Keep the HTTP hooks and only add uninstaller cleanup.** This covers one of the four cases. Rejected. Uninstaller cleanup is kept as a complement (decision 9).

### 2. The relay is the app's own executable, in exec form, synchronous

Each Better RPC entry becomes:

```json
{ "type": "command", "command": "<absolute path of the app executable>", "args": ["--claude-code-hook"], "timeout": 5 }
```

`lib.rs` checks the process arguments before `tauri::Builder` runs. With `--claude-code-hook` it runs the relay and returns, without starting Tauri, a window, the logger or a Tokio runtime. On Windows the executable is a GUI-subsystem binary, so no console window appears. Exec form means no shell is involved. Quoting, Git Bash and PowerShell differences, and paths with spaces such as `%LOCALAPPDATA%\Better Rich Presence\` stop mattering. The entry sets no `shell`, `async` or `onFailure` field. `timeout: 5` is Claude Code's backstop. The relay's own deadline is shorter (decision 3).

The relay is synchronous, as the HTTP hooks were. The session tracker depends on event order (`PreToolUse` → `PostToolUse` → `Stop`), and the docs promise no order for async hooks.

**Alternatives considered:**

- **A separate sidecar binary (`bundle.externalBin`).** It would start faster, but it adds a second artifact per target triple and changes to the installer, the updater and the Linux packages, and the two binaries would have to stay in sync. Revisit only if the latency check in Verification fails.
- **A shell one-liner (`curl ... || true`).** It depends on `curl` and on which shell Claude Code picks (Git Bash, `sh` or PowerShell), and the shell would need to read the token. Rejected.
- **`async: true`.** It removes the wait, but it gives up event order. Claude Code also still parses async stdout, so the relay's no-stdout rule would still be needed. Kept as a fallback only for `PostToolUse` (a heartbeat whose order does not matter) if latency is too high.

### 3. The relay never influences Claude Code

The relay always exits with code 0 and writes nothing to stdout or stderr. This holds on every path: success, no app running, malformed input, I/O error, or a panic, which is caught at the relay entry point. Exit code 2 would block a tool call, and stdout from `UserPromptSubmit` would be injected into the conversation.

The relay reads stdin up to 8 MiB and keeps it in memory. It then reads and drops the rest, so Claude Code never sees a broken pipe. An oversized or malformed payload is discarded. Network steps share one deadline of 1 second: connect, write and read each get the time that remains.

### 4. Liveness comes from a lock held by the app, and the endpoint comes from a per-user file

Two files live in a per-user directory:

- Windows: `%LOCALAPPDATA%\better-rich-presence\`. This is under the user profile, so its ACL allows only the user, SYSTEM and Administrators.
- Linux: `$XDG_RUNTIME_DIR/better-rich-presence/`, which is tmpfs, private to the user, and emptied at logout. If `XDG_RUNTIME_DIR` is unset, the directory is `$XDG_STATE_HOME/better-rich-presence/`, falling back to `~/.local/state/better-rich-presence/`. The directory is created `0700` and files `0600`.

The app and the relay resolve this directory with the same function, not Tauri's path API, so they always agree.

- `claude-code.lock`: the app creates it at start and holds an exclusive `std::fs::File::try_lock()` for its whole life. The OS releases the lock when the process ends for any reason. A relay that is checking the lock holds a shared lock for a few microseconds, so the app retries for up to 1 second before it decides that another instance holds the lock.
- `claude-code-endpoint.json`: `{ "port": <u16>, "token": "<hex>" }`. The app writes it atomically (temporary file, then rename) after the listener has bound. It deletes the file when the listener stops (integration off, Disconnect) and on `RunEvent::Exit`. At start, after taking the lock and before anything else, it deletes a stale copy.

The relay:

1. Opens `claude-code.lock` without creating it. If the file is missing, it discards the event.
2. Calls `try_lock_shared()`. If that succeeds, no instance is running: it releases the lock and discards the event.
3. If the lock is held, it reads `claude-code-endpoint.json`. If the file is missing, the listener is off and the event is discarded.
4. Otherwise it POSTs to `127.0.0.1:<port>`.

Only the instance that holds the lock runs the Claude Code listener. A second instance shows the listener as not running, with a status message. This also fixes two OS users colliding: each user has their own lock, endpoint file and port.

A process that squats the old fixed port, or any other port, receives nothing. The relay sends only to the port that this user's live instance published after binding it. Another OS user can see a listening port in `netstat`, but cannot bind it while the app holds it, and cannot read the endpoint file.

**Alternatives considered:**

- **PID plus process start time in the endpoint file.** It works, but it needs OS-specific code to read another process's start time (`GetProcessTimes`, or a `/proc/<pid>/stat` parser) for the same result the lock gives with `std` alone.
- **PID plus executable path.** It breaks under AppImage, where every run mounts at a new path.
- **Keep the fixed port and add only the lock.** It would close the leak, but users and other software would still collide on one well-known port.
- **A named pipe or Unix socket.** The socket's existence would be the liveness signal and filesystem permissions would authenticate the server. But it is a second transport per OS, and it would replace a receiver that was just reviewed. Revisit if the TCP receiver is ever retired.

### 5. A per-run token, sent in a header, stored nowhere durable

When the listener starts, it creates a new token (24 random bytes, hex, from `getrandom` as today). The token exists only in memory and in the endpoint file. The relay sends `Authorization: Bearer <token>`. The receiver compares it in constant time and ignores any `token` query parameter. At start the app deletes the stored `claude_code_hook_token` from its settings store.

A token is still needed. The loopback port is reachable by every local user, and without it any process could inject fake Claude Code activity into the presence. A token from an earlier run, for example one copied from an old `settings.json` or a backup, is useless.

**Alternatives considered:**

- **Keep HTTP hooks with a literal `headers: { "Authorization": "Bearer <token>" }`.** This takes the token out of URLs and access logs. But it stays in `settings.json`, and a squatter still receives the payload and the header. Rejected. It is the fallback if the maintainer rejects the relay.
- **`allowedEnvVars` interpolation.** It needs a user-level environment variable that every process in the session can read. That is worse.

### 6. The relay minimises the payload

The relay parses stdin into the domain type `ClaudeHookPayload`, which already ignores unknown fields such as `tool_response`. It keeps `session_id`, `hook_event_name`, `cwd`, `transcript_path`, `permission_mode`, `tool_name`, `tool_input.{file_path, notebook_path, path}`, `notification_type` and `agent_type`. It replaces `prompt` with `sanitize_chat_title(prompt)`, which is the first non-empty line, capped at 64 bytes. It serialises the result and sends it.

Tool output, shell commands, file contents passed to `Write` and `Edit`, and full prompts no longer reach the app process at all. The receiver's 256 KiB body limit stays. Large tool outputs no longer hit it, so they stop causing `413` responses and lost events.

The domain already sanitises the prompt the same way. Doing it again in the relay changes nothing the user sees, because the function is idempotent. `ClaudeHookPayload` and `ClaudeToolInput` gain `Serialize`. `serde` is allowed in `domain/`.

### 7. Switching the integration off neutralises the hooks, and Disconnect removes them

With `claude_code_enabled = false`, the app stops the listener and deletes the endpoint file. It does not touch Claude Code's `settings.json`. The relay finds no endpoint and discards the event. The toggle is a display preference that users flip back and forth. Rewriting `settings.json` each time would race the user's edits and fire `ConfigChange` in every open session. Disconnect stays the way to remove the hooks, and it now removes both the command entries and any legacy HTTP entries.

The cost is a short-lived process per Claude Code event while the integration is off. **Alternative:** remove the hooks on off and re-add them on on. Rejected for the reasons above. It is open question 3.

### 8. Start-up repair and migration

At start, after taking the lock, the app inspects Claude Code's `settings.json`.

- If it finds no Better RPC entries, it writes nothing: the user never connected, or disconnected.
- If it finds Better RPC entries, it treats them as the user's consent. When any of them is a legacy HTTP entry, points to another executable path, or is missing for one of the 11 events, the app rewrites all of them to the current form in one atomic write, using the existing `write_json_atomic`.
- If the file is malformed, it is left untouched and the status reports the error, as Connect does today.

The app identifies its own entries in two ways. A command entry whose `args` contain `--claude-code-hook` is one, whatever the path. A legacy HTTP entry is matched as `is_better_rpc_hook` matches it today: a loopback URL ending in `/hooks/claude-code`. `inspect` reports `Installed` only when every event has exactly one entry in the current form with the current executable path.

The executable path is `std::env::current_exe()`. Under a Linux AppImage it is `$APPIMAGE`, because `current_exe()` points inside a mount that changes on every run.

The migration is automatic and does not wait for the user to click Reconnect. The legacy form is the vulnerable one, and many users never open Settings again after connecting. The repair rewrites only entries the user already opted into. Users who added their own matcher to a Better RPC entry lose that edit. This is documented in the changelog.

### 9. Uninstall: an NSIS hook on Windows, fail-closed on Linux

`src-tauri/windows/hooks.nsh` defines `NSIS_HOOK_PREUNINSTALL`. When `$UpdateMode <> 1`, it runs `ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --remove-claude-code-hooks'`. That mode also starts no Tauri and no window. It removes Better RPC entries in both forms from:

- every settings path in an install record, and
- the settings path resolved from the uninstaller's environment.

The mode skips malformed files and always exits 0. Removal never blocks or fails an uninstall. The hook runs before `CheckIfAppIsRunning`, so the app may still be running. That is safe, because the app writes hooks only on Connect and during the start-up repair.

The install record is `claude-code-installs.json` in the app's durable local data directory (`%LOCALAPPDATA%\better-rich-presence\` on Windows, `~/.local/share/better-rich-presence/` on Linux). It lists the absolute settings paths that Connect or the repair wrote to. Disconnect removes the path it cleaned. The record exists because the uninstaller may not see a `CLAUDE_CONFIG_DIR` that was set only in a shell profile.

On Linux, `.deb` and `.rpm` maintainer scripts run as root, once per machine. Editing every user's home directory from a package script is not acceptable, and an AppImage has no uninstall step. On Linux the design relies on decision 1 instead: once the executable is gone, Claude Code reports a non-blocking "can't start" error and nothing is sent. The README tells Linux users to Disconnect before uninstalling, and shows how to delete the entries by hand.

**Alternatives considered:**

- **Editing JSON in NSIS script.** NSIS has no JSON support, so this would be fragile.
- **`NSIS_HOOK_POSTUNINSTALL`.** The executable is already deleted by then.
- **A persisted "connected" flag that re-installs the hooks at every start.** It would also survive an update that could not be told apart from an uninstall. The template shows that `$UpdateMode` tells them apart, so this stays a contingency for task 8.4.

### 10. Per-run port, and `claude_code_port` is removed

The listener binds `127.0.0.1:0` and reads the port from `local_addr()`. The `Host` check uses that port, and `ClaudeCodeStatus.endpoint_url` shows it, still without the token. `Settings.claude_code_port` and `DEFAULT_CLAUDE_CODE_PORT` are removed. `Settings` has no `deny_unknown_fields`, so stored configurations that still contain the key load as before. The Settings UI never exposed the port. It could be changed only by editing the store file.

### 11. Layering

- `domain/claude_code.rs`: `Serialize` on the payload types, the pure minimisation function, and the `--claude-code-hook` marker constant. Only `std` and `serde`.
- `infrastructure/claude_code_endpoint.rs`: directory resolution, OS-specific through `#[cfg(target_os = …)]` submodules; the lock; and writing, reading and deleting the endpoint file. A pure parser for the endpoint file sits next to it, with unit tests.
- `infrastructure/claude_code_relay.rs`: reading stdin, the request builder (pure and unit-tested), and the `std::net::TcpStream` POST with the shared deadline. No Tokio.
- `interface/cli.rs`: a pure parser from process arguments to `App`, `ClaudeCodeHook` or `RemoveClaudeCodeHooks`. `lib.rs`, the composition root, dispatches on it.
- `services/claude_code_config.rs` and `services/claude_code_server.rs` are changed in place, following the rule for code that has not migrated yet. No new imports of `infrastructure` from `domain` or `application`.

## Risks / Trade-offs

- **[A process start per hook event adds latency to every tool call]** → Exec form avoids a shell, and the relay does no Tauri or Tokio set-up. Verification measures p50 and p95 per event against the current HTTP hooks, with a budget of 100 ms added at p95 on Windows. If the budget is exceeded, move `PostToolUse` to `async: true` first, then consider a sidecar (decision 2).
- **[Claude Code versions without exec form]** → An older version that ignores `args` would run `command` through a shell. On Windows the path has spaces and would fail to start, which fails closed. On Linux (`/usr/bin/better-rich-presence`) it could start the full app without the relay flag on every event. Task 1.1 finds the minimum version. The README and Settings state it. Open question 2 asks whether the app should also refuse to start the GUI when stdin is a pipe and no flag is given.
- **[Windows releases a dead process's locks "after a delay"]** → For that brief time the relay may still see the lock as held. After a crash it would then read a stale endpoint file and connect to a port that nobody owns. A squatter would need to bind that exact random port, which it cannot learn, in that window. Accepted.
- **[Network home directories without working locks]** → If the app cannot take the lock, it does not start the listener, and the status says why. This fails closed. Using `XDG_RUNTIME_DIR`, which is local tmpfs, avoids NFS on Linux.
- **[Hand-edited Better RPC entries are overwritten by the repair]** → Documented in the changelog. User-owned hooks are never touched.
- **[A one-time `ConfigChange` in every open session when the migration runs]** → Accepted. It happens once.
- **[Downgrading to an older app version]** → The old version does not recognise command entries, so it reports "not connected". If the user then clicks Connect, it adds HTTP entries next to the command entries. Those command entries discard, because no endpoint file exists. Documented: Disconnect before downgrading.
- **[`tauri.conf.json` holds the uncommitted 1.1.1 release preparation]** → The implementation edits only the `bundle.windows.nsis` block, after that release is committed.

## Migration Plan

1. Ship the relay, the receiver changes, the lock and endpoint files, the repair and the NSIS hook in one release.
2. On the first start of that release, the app:
   - takes the lock and deletes any stale endpoint file;
   - deletes `claude_code_hook_token` from the settings store;
   - rewrites legacy HTTP entries to command entries and records the settings path;
   - binds a random port and writes the endpoint file.
3. Running Claude Code sessions pick up the new entries through their file watcher. From then on, nothing is posted to `47892`.
4. Rollback: install the previous version, then Disconnect and Connect in it. The command entries it does not recognise stay inert. Remove them by hand, or Disconnect in the new version before downgrading.

## Open Questions

1. Is one short-lived process per Claude Code hook event acceptable? If not, the lighter but weaker option is to remove the hooks on `RunEvent::Exit` and when switched off, plus uninstaller cleanup and a header token (decision 1). It does not cover crashes, OS shutdown, or uninstalls on Linux.
2. Which Claude Code version is the minimum, given that exec form (`args`) is required? Should the app guard against an older Claude Code starting the full app on Linux (Risks)?
3. Should switching the integration off also remove the hooks? Decision 7 keeps them and makes them inert.
4. Is removing `claude_code_port` from the `Settings` payload acceptable, or should it stay as an ignored field for one release?
