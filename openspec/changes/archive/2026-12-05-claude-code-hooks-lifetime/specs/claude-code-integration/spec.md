## MODIFIED Requirements

### Requirement: Local HTTP hook receiver
The system SHALL run an HTTP/1.1 listener bound strictly to `127.0.0.1`, on a port chosen by the operating system each time the listener starts, ONLY when `claude_code_enabled` is `true`, Better RPC hooks are installed, and this app instance holds the per-user Claude Code lock. The listener SHALL accept authenticated hook POST requests from the Better RPC hook relay at `/hooks/claude-code` and health checks at `/health`. Each time it starts, the listener SHALL create a new random token, kept only in memory and in the per-user endpoint file. The token SHALL NOT be written to Claude Code's settings or to the app's settings store.

The listener SHALL require that token in an `Authorization: Bearer <token>` header and SHALL ignore a `token` query parameter. It SHALL also require `Content-Type: application/json` and a loopback `Host` header whose port, when present, equals the bound port. It SHALL reject requests carrying `Origin` or `Sec-Fetch-Site` browser headers, and SHALL bound request bodies to 256 KiB and concurrent connections to 16.

#### Scenario: Receiving a valid hook event
- **WHEN** the relay sends `POST /hooks/claude-code` with `Authorization: Bearer <token>` for the current listener, `Content-Type: application/json`, a loopback `Host`, no browser fetch headers, and a valid JSON hook payload
- **THEN** the server responds immediately with HTTP `200 OK` and JSON body `{}`
- **AND** forwards the parsed event to the presence engine without blocking the relay

#### Scenario: Rejecting unauthenticated or browser-originated requests
- **WHEN** a client sends `POST /hooks/claude-code` without a valid `Authorization` header, with the token only in the query string, with a non-JSON `Content-Type`, with a non-loopback `Host`, or with an `Origin` or `Sec-Fetch-Site` header
- **THEN** the server responds with `401 Unauthorized`, `415 Unsupported Media Type`, or `403 Forbidden` and does not alter active sessions

#### Scenario: Token and port change on every listener start
- **WHEN** the listener stops and starts again, because the integration was switched off and on or the app restarted
- **THEN** it listens on a newly chosen port with a new token
- **AND** a request carrying the previous token is rejected with `401 Unauthorized`

#### Scenario: Stored token from earlier versions is deleted
- **WHEN** the app starts and its settings store contains `claude_code_hook_token`
- **THEN** the key is removed from the store and never used

#### Scenario: Supporting chunked transfer encoding
- **WHEN** an authenticated client sends `POST /hooks/claude-code` using `Transfer-Encoding: chunked`
- **THEN** the server decodes the chunked body incrementally in linear time and processes the JSON payload identically to a `Content-Length` request

#### Scenario: Rejecting malformed payloads safely
- **WHEN** an authenticated client sends invalid JSON to `POST /hooks/claude-code`
- **THEN** the server responds with HTTP `400 Bad Request` and does not crash or alter active sessions

#### Scenario: Listener bind failure does not crash the app
- **WHEN** the listener cannot bind a loopback port
- **THEN** the app continues running normally
- **AND** `get_claude_code_status` reports `server_listening: false` with a human-readable `server_error`
- **AND** no endpoint file is published, so the relay discards events

### Requirement: Non-destructive Claude Code hook configuration
The system SHALL install, inspect, and remove Better RPC's hooks in `$CLAUDE_CONFIG_DIR/settings.json` (when `CLAUDE_CONFIG_DIR` is set) or `<home>/.claude/settings.json` without modifying or deleting any other settings or user-defined hooks, preserving symlinks and restrictive file permissions (`0600` on Unix when creating a new file).

Each Better RPC entry SHALL be an exec-form command hook with these fields and no others:
- `type: "command"`
- `command`: the absolute path of the app executable; for a Linux AppImage, the AppImage file named by `$APPIMAGE`
- `args: ["--claude-code-hook"]`
- `timeout: 5`

Entries SHALL NOT contain a URL, a port, a token, or a `shell`, `async`, or `onFailure` field. The system SHALL recognise two kinds of entries as its own:
- command entries whose `args` contain `--claude-code-hook`, whatever their `command` path
- legacy HTTP entries: `type: "http"` with a loopback URL whose path ends in `/hooks/claude-code`

#### Scenario: Connecting hooks to an existing settings file
- **WHEN** the user invokes `connect_claude_code` and `~/.claude/settings.json` already contains other settings and custom hooks
- **THEN** the system preserves every existing key and custom hook
- **AND** adds one Better RPC command entry for each of `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `Notification`, `Stop`, `StopFailure`, `SubagentStart`, `SubagentStop`, `CwdChanged`, and `SessionEnd`
- **AND** does not add hooks to `SessionStart` or `PermissionRequest`
- **AND** records the absolute settings path in the app's install record
- **AND** `ClaudeCodeStatus.endpoint_url` omits the token

#### Scenario: Legacy HTTP hooks are marked outdated
- **WHEN** `~/.claude/settings.json` contains a Better RPC `type: "http"` entry, with or without a token in its URL
- **THEN** `inspect_settings_file` reports `ClaudeHookInstallState::Outdated`

#### Scenario: Entries for another executable path are marked outdated
- **WHEN** `~/.claude/settings.json` contains Better RPC command entries whose `command` is not the current executable path
- **THEN** `inspect_settings_file` reports `ClaudeHookInstallState::Outdated`

#### Scenario: Connecting is idempotent and replaces legacy entries
- **WHEN** `connect_claude_code` is invoked while Better RPC entries of either kind are already installed
- **THEN** every event ends with exactly one Better RPC command entry and no legacy HTTP entry

#### Scenario: Disconnecting removes only Better RPC hooks
- **WHEN** the user invokes `disconnect_claude_code`
- **THEN** Better RPC command entries and legacy HTTP entries are removed
- **AND** user-defined hooks on the same events and all other settings remain intact
- **AND** active Claude Code sessions in the engine are cleared, the localhost listener is stopped, the endpoint file is deleted, and the settings path is removed from the install record

#### Scenario: Invalid settings JSON is never overwritten
- **WHEN** `~/.claude/settings.json` contains malformed JSON
- **THEN** `connect_claude_code` and `disconnect_claude_code` return an error and leave the file untouched

## ADDED Requirements

### Requirement: Fail-closed Claude Code hook relay
When the app executable is started with `--claude-code-hook`, it SHALL act as a hook relay. It SHALL NOT start the user interface, the Tauri runtime, the logger, or an async runtime. The relay SHALL forward an event only when this user's app instance is running and listening, and SHALL forward only the fields the presence uses. Whatever happens, the relay SHALL write nothing to stdout or stderr and SHALL exit with code `0`, so it can never block, change, or add context to Claude Code's behaviour.

The relay SHALL:
- read the payload from stdin, keeping at most 8 MiB and reading and discarding the rest
- check the per-user lock, and forward only when another process holds it
- read the per-user endpoint file, and forward only when it exists
- forward only `session_id`, `hook_event_name`, `cwd`, `transcript_path`, `permission_mode`, `tool_name`, `tool_input.file_path`, `tool_input.notebook_path`, `tool_input.path`, `notification_type`, `agent_type`, and the sanitized chat title of `prompt` (its first non-empty line, at most 64 bytes)
- send them to the published loopback port with the published token in an `Authorization: Bearer` header
- give up on all network steps within 1 second in total

#### Scenario: Forwarding while the app is listening
- **WHEN** Claude Code runs the relay for a `PreToolUse` event with `tool_name: "Bash"`, a `tool_input.command`, and a `cwd`, and the app is running with the integration on
- **THEN** the relay POSTs a payload with `session_id`, `hook_event_name`, `cwd`, and `tool_name` to the published port
- **AND** the forwarded payload contains no `tool_input.command`, no `tool_response`, and no field outside the allowed list
- **AND** the relay exits with code `0` and empty stdout

#### Scenario: Prompt text is reduced before it leaves the relay
- **WHEN** the relay receives a `UserPromptSubmit` payload whose `prompt` has several lines
- **THEN** the forwarded `prompt` is only the sanitized first line, at most 64 bytes

#### Scenario: App not running
- **WHEN** Claude Code runs the relay and no app instance holds the per-user lock, because the app was quit, crashed, was killed, or the machine restarted
- **THEN** the relay opens no network connection, discards the payload, and exits with code `0`

#### Scenario: Integration switched off
- **WHEN** Claude Code runs the relay while the app is running with `claude_code_enabled` set to `false`
- **THEN** the relay finds no endpoint file, opens no network connection, discards the payload, and exits with code `0`

#### Scenario: Unresponsive listener
- **WHEN** the published port accepts the connection but never answers
- **THEN** the relay gives up within 1 second and exits with code `0`

#### Scenario: Malformed or oversized input
- **WHEN** stdin holds invalid JSON or more than 8 MiB
- **THEN** the relay reads stdin to the end, discards it, opens no network connection, and exits with code `0`

#### Scenario: A squatter on the old fixed port receives nothing
- **WHEN** another process listens on `127.0.0.1:47892` and Claude Code runs the relay, whether the app is running or not
- **THEN** that process receives no connection from the relay

### Requirement: Claude Code hook lifetime
Better RPC hooks SHALL remain in Claude Code's settings from Connect until Disconnect, or until the app is uninstalled on Windows. They SHALL be inert whenever no app instance is serving them.

The app SHALL keep its per-user runtime files in a directory readable only by the user:
- Windows: `%LOCALAPPDATA%\better-rich-presence\`
- Linux: `$XDG_RUNTIME_DIR/better-rich-presence/`, or else `$XDG_STATE_HOME/better-rich-presence/`, or else `~/.local/state/better-rich-presence/`. The directory is created `0700` and its files `0600`.

Lock and endpoint file:
- A running instance SHALL hold an exclusive lock on `claude-code.lock` for its whole life.
- It SHALL publish `claude-code-endpoint.json` (port and token) only while its listener is bound, and SHALL delete it when the listener stops and when the app exits.
- At start, after taking the lock and before binding, it SHALL delete a stale endpoint file.
- Only the instance holding the lock SHALL run the Claude Code listener.

Switching the integration off SHALL NOT modify Claude Code's settings.

#### Scenario: Quit from the tray
- **WHEN** the user quits the app from the tray while Claude Code sessions are running
- **THEN** the endpoint file is deleted and the lock is released
- **AND** later hook events send nothing anywhere

#### Scenario: Crash, kill, or OS shutdown
- **WHEN** the app process ends without running its exit handler
- **THEN** the operating system releases the lock and the relay discards later hook events
- **AND** on the next start the app deletes the stale endpoint file before it binds a new port

#### Scenario: Integration switched off
- **WHEN** the user turns off `claude_code_enabled`
- **THEN** the listener stops and the endpoint file is deleted
- **AND** Claude Code's `settings.json` is not modified

#### Scenario: Second instance
- **WHEN** a second instance of the app starts for the same user while the first one holds the lock
- **THEN** the second instance does not start the Claude Code listener and reports that another instance serves Claude Code
- **AND** the first instance keeps receiving hook events

#### Scenario: In-app update keeps the hooks
- **WHEN** the in-app updater runs the Windows installer, which runs the previous uninstaller with `/UPDATE`
- **THEN** the uninstaller does not remove the Better RPC entries
- **AND** after the updated app starts, hook events reach it again

#### Scenario: Uninstall on Windows removes the hooks
- **WHEN** the user uninstalls the app on Windows
- **THEN** before any file is deleted, the uninstaller runs the app executable with `--remove-claude-code-hooks`
- **AND** that mode removes Better RPC entries of both kinds from every settings path in the install record and from the currently resolved settings path, without changing other settings or user hooks
- **AND** the uninstall completes even if a settings file is malformed or cannot be written

#### Scenario: Executable removed without cleanup
- **WHEN** the app executable no longer exists, for example after a Linux package removal, and Claude Code fires a hook event
- **THEN** the hook fails to start, Claude Code treats it as a non-blocking error, and no payload is sent anywhere

### Requirement: Start-up repair of Claude Code hook entries
At start, after taking the per-user lock, the app SHALL inspect Claude Code's `settings.json`. When Better RPC entries of either kind are present but any of them is a legacy HTTP entry, points to another executable path, or is missing for one of the subscribed events, the app SHALL rewrite all Better RPC entries to the current command form in one atomic write. When no Better RPC entry is present, the app SHALL NOT write to the file.

#### Scenario: Legacy HTTP hooks are migrated automatically
- **WHEN** the updated app starts and `~/.claude/settings.json` contains Better RPC `type: "http"` entries pointing at `127.0.0.1:47892`
- **THEN** they are replaced by Better RPC command entries for the same 11 events, and user-defined hooks are unchanged
- **AND** the settings path is added to the install record
- **AND** `inspect_settings_file` reports `ClaudeHookInstallState::Installed`

#### Scenario: Executable moved
- **WHEN** the app starts from a different executable path than the one in its command entries, for example a renamed AppImage
- **THEN** the entries are rewritten to the current path

#### Scenario: Never connected or disconnected
- **WHEN** the app starts and `~/.claude/settings.json` contains no Better RPC entry
- **THEN** the file is not written

#### Scenario: Already current
- **WHEN** the app starts and every subscribed event has exactly one Better RPC command entry with the current executable path
- **THEN** the file is not written

#### Scenario: Malformed settings at start
- **WHEN** the app starts and `~/.claude/settings.json` contains malformed JSON
- **THEN** the file is left untouched and `ClaudeCodeStatus.server_error` reports the problem
