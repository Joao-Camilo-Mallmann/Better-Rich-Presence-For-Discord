## MODIFIED Requirements

### Requirement: Local HTTP hook receiver
The system SHALL run an HTTP/1.1 listener bound strictly to `127.0.0.1` on the configured Claude Code port (default `47892`) ONLY when `claude_code_enabled` is `true` and Better RPC hooks are installed, accepting authenticated Claude Code hook POST requests at `/hooks/claude-code` and health checks at `/health`. The listener SHALL require a per-install hook token (`?token=<token>`), `Content-Type: application/json`, and a loopback `Host` header, SHALL reject requests carrying `Origin` or `Sec-Fetch-Site` browser headers, and SHALL bound request bodies to 256 KiB and concurrent connections to 16.

#### Scenario: Receiving a valid hook event
- **WHEN** Claude Code sends `POST /hooks/claude-code?token=<token>` with `Content-Type: application/json`, a loopback `Host`, no browser fetch headers, and a valid JSON hook payload
- **THEN** the server responds immediately with HTTP `200 OK` and JSON body `{}`
- **AND** forwards the parsed event to the presence engine without blocking Claude Code

#### Scenario: Rejecting unauthenticated or browser-originated requests
- **WHEN** a client sends `POST /hooks/claude-code` without a valid token, with a non-JSON `Content-Type`, with a non-loopback `Host`, or with an `Origin` or `Sec-Fetch-Site` header
- **THEN** the server responds with `401 Unauthorized`, `415 Unsupported Media Type`, or `403 Forbidden` and does not alter active sessions

#### Scenario: Supporting chunked transfer encoding
- **WHEN** an authenticated client sends `POST /hooks/claude-code?token=<token>` using `Transfer-Encoding: chunked`
- **THEN** the server decodes the chunked body incrementally in linear time and processes the JSON payload identically to a `Content-Length` request

#### Scenario: Rejecting malformed payloads safely
- **WHEN** an authenticated client sends invalid JSON to `POST /hooks/claude-code?token=<token>`
- **THEN** the server responds with HTTP `400 Bad Request` and does not crash or alter active sessions

#### Scenario: Listener bind failure does not crash the app
- **WHEN** the configured localhost port is already in use when the listener starts
- **THEN** the app continues running normally
- **AND** `get_claude_code_status` reports `server_listening: false` with a human-readable `server_error`

### Requirement: Non-destructive Claude Code hook configuration
The system SHALL install, inspect, and remove Better RPC's HTTP hooks in `$CLAUDE_CONFIG_DIR/settings.json` (when `CLAUDE_CONFIG_DIR` is set) or `<home>/.claude/settings.json` without modifying or deleting any other settings or user-defined hooks, preserving symlinks and restrictive file permissions (`0600` on Unix when creating a new file).

#### Scenario: Connecting hooks to an existing settings file
- **WHEN** the user invokes `connect_claude_code` and `~/.claude/settings.json` already contains other settings and custom hooks
- **THEN** the system preserves every existing key and custom hook
- **AND** adds Better RPC HTTP hooks (`type: "http"`, `url: "http://127.0.0.1:<port>/hooks/claude-code?token=<token>"`, `timeout: 2`) for `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `Notification`, `Stop`, `StopFailure`, `SubagentStart`, `SubagentStop`, `CwdChanged`, and `SessionEnd`
- **AND** does not add hooks to `SessionStart` or `PermissionRequest`
- **AND** `ClaudeCodeStatus.endpoint_url` omits the secret token

#### Scenario: Legacy tokenless hooks are marked outdated
- **WHEN** `~/.claude/settings.json` contains a Better RPC hook URL without the current per-install token
- **THEN** `inspect_settings_file` reports `ClaudeHookInstallState::Outdated`

#### Scenario: Connecting is idempotent
- **WHEN** `connect_claude_code` is invoked when Better RPC hooks are already installed
- **THEN** no duplicate Better RPC hook entries are created

#### Scenario: Disconnecting removes only Better RPC hooks
- **WHEN** the user invokes `disconnect_claude_code`
- **THEN** only Better RPC's `/hooks/claude-code` HTTP hook entries are removed
- **AND** user-defined hooks on the same events and all other settings remain intact
- **AND** active Claude Code sessions in the engine are cleared and the localhost HTTP listener is stopped

#### Scenario: Invalid settings JSON is never overwritten
- **WHEN** `~/.claude/settings.json` contains malformed JSON
- **THEN** `connect_claude_code` and `disconnect_claude_code` return an error and leave the file untouched

### Requirement: Local session metadata enrichment
The system SHALL enrich tracked Claude Code sessions with chat title, model name, and git branch read locally from a validated regular `.jsonl` `transcript_path` inside the resolved Claude config directory and validated repository `.git/HEAD` near `cwd`, without sending any data externally or blocking hook responses.

#### Scenario: Extracting explicit chat title, model, and branch from transcript
- **WHEN** a hook event includes `transcript_path` pointing to a regular `.jsonl` file inside the Claude config directory containing `custom-title`, `assistant` (`message.model`), and `gitBranch` entries
- **THEN** the session metadata is updated with the sanitized chat title, formatted model name (e.g. `Claude Opus 4.6`), and git branch

#### Scenario: Transcript paths outside Claude config directory are ignored
- **WHEN** a hook event includes a `transcript_path` outside `$CLAUDE_CONFIG_DIR` / `~/.claude` or pointing to a non-regular file
- **THEN** the metadata reader ignores `transcript_path` without opening it

#### Scenario: Falling back to prompt locally and reading .git/HEAD
- **WHEN** a session has no explicit `custom-title`, `summary`, or `agent-name` in its transcript
- **THEN** the system stores a sanitized `last-prompt` or `UserPromptSubmit` `prompt` text locally for the in-app chats list only (never for Discord), and reads `.git/HEAD` from `cwd` (or up to 5 parent directories, validating `.git` worktree pointers contain a `.git` component) to resolve the git branch

#### Scenario: Explicit title upgrades a prompt fallback
- **WHEN** a session initially has a prompt-derived fallback title and later receives an explicit `custom-title`, `summary`, or `agent-name`
- **THEN** the explicit title replaces the prompt fallback, and subsequent fallback prompts never overwrite an explicit title

#### Scenario: Large transcript files are read with a bounded cap
- **WHEN** a `transcript_path` JSONL file exceeds 192 KiB
- **THEN** the metadata reader reads only a bounded head and tail slice instead of loading the entire file into memory

### Requirement: Chat title visibility setting
The system SHALL provide a `claude_code_show_chat_title` setting (defaulting to `false`) that controls whether an explicit chat title is included in the Discord `state` line. Prompt-derived fallback titles SHALL remain local to the app and SHALL NOT be published to Discord even when `claude_code_show_chat_title` is `true`.

#### Scenario: Hiding chat title on Discord
- **WHEN** `claude_code_show_chat_title` is `false` or the session only has a prompt-derived fallback title
- **THEN** Discord `state` shows only the sanitized action without the chat title, while the in-app chats list continues displaying chat titles locally
