# Design: Security and Privacy Hardening

## Context

Better Rich Presence runs a privileged desktop backend (reading active windows, `/proc`, `~/.claude/settings.json`, and local transcripts) paired with a Tauri WebView and a localhost HTTP hook receiver, publishing activity summaries to Discord's public Rich Presence API. Every input boundary (localhost HTTP, window titles, `/proc`, transcripts, WebView, CDN URLs, and terminal logs) must enforce least privilege and privacy-by-default.

## Goals / Non-Goals

- **Goals**:
  - Authenticate and lifecycle-gate the Claude Code localhost hook server and restrict transcript/git reads to validated regular files.
  - Ensure disabled rules, privacy-sensitive apps, private browsing windows, and raw prompts never leak to Discord.
  - Tighten Tauri WebView CSP/capabilities, pin CDN icon references to release tags, and prefer bundled icons locally.
  - Eliminate `PATH` hijacking and cross-user PID collisions on Linux, terminal escape injection in logs, and missing HTTP security headers on Netlify.
- **Non-Goals**:
  - Changing the Discord IPC protocol or requiring user-supplied Discord Application IDs.
  - Breaking custom `{title}` templates in explicitly enabled user rules.

## Decisions

1. **Per-install Claude Code hook token**:
   - Generate a 24-byte (48 hex char) random token using `getrandom` (`0.3`) and persist it in `settings.json` under `"claude_code_hook_token"` (outside the `Settings` struct so frontend `update_settings` never overwrites or exposes it).
   - Write `http://127.0.0.1:<port>/hooks/claude-code?token=<token>` into `~/.claude/settings.json`. Keep `ClaudeCodeStatus.endpoint_url` token-free for UI display and logging.
   - `ClaudeServerManager` starts the TCP listener only when `claude_code_enabled` is `true` and `install_state == Installed`, and aborts it immediately on disconnect or when disabled.
   - Constant-time token comparison, `Content-Type: application/json`, loopback `Host` validation, rejection of `Origin`/`Sec-Fetch-Site`, 256 KiB body cap, 16-connection semaphore, linear chunked decoding, and 32-session tracker cap prevent spoofing and DoS.

2. **Validated local metadata reads**:
   - `read_bounded_transcript` canonicalizes both `allowed_root` (`$CLAUDE_CONFIG_DIR` or `~/.claude`) and `transcript_path`, requiring `starts_with`, `.jsonl` extension, and `file_type().is_file()`.
   - `read_git_branch_from_cwd` canonicalizes `cwd`, reads `.git/HEAD` and `.git` pointers with bounded regular-file reads (1024 bytes), and requires `gitdir:` targets to contain a `.git` path component.

3. **Disabled-rule and privacy suppression**:
   - `is_disabled_by_rule` checks `[effective_name, raw_process]` and `aliases` against disabled rules (excluding `claude_code`) before any fallback presence runs, returning `None` and clearing `current_data` + syncing UI state.
   - `EngineEvent::ClaudeCodeConfigChanged` unconditionally triggers `restore_window_presence` when Claude Code is not taking precedence so rule edits/toggles apply immediately.
   - `is_privacy_sensitive_app` and `is_private_browsing_title` suppress default presence when no enabled rule explicitly opts in. `format_app_presence` uses safe generic text (`"Active"` / `"Analyzing data"`) for `security`, `database`, `data`, and unknown apps.
   - `claude_code_show_chat_title` defaults to `false`, and `ClaudeSession::state_text_rich` only appends `chat_title` when `has_explicit_title` is `true` so raw prompt text never leaves the machine.

4. **Tauri CSP, capabilities, icons & React**:
   - Split production `csp` (no `'unsafe-inline'` in `script-src`, no `localhost:1420`) from `devCsp` in `src-tauri/tauri.conf.json`, and drop unused `store:default` from `src-tauri/capabilities/default.json`.
   - Restrict `is_image_url` to `https://` and pin `JSDELIVR_BASE` / `LOGO_IMAGE_URL` to `@v<CARGO_PKG_VERSION>`.
   - Update `AppIcon.tsx` to resolve bundled `/assets/icons/*.png` and `/logo-256.png` first, and replace imperative DOM creation in `PresenceCard.tsx` with React state.

5. **Linux, logging & Netlify**:
   - `backends.rs` resolves helper binaries exclusively from root-owned, non-group/world-writable trusted directories (`/usr/bin`, `/bin`, `/usr/local/bin`, `/run/current-system/sw/bin`).
   - `ProcessScanner` filters `/proc/<pid>` to `my_uid` and keys its cache by `(starttime, name)` parsed from `/proc/<pid>/stat`.
   - `logger.rs` strips all control characters via `sanitize_log_text` before formatting terminal lines or emitting `"app-log"`.
   - `netlify.toml` adds `X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`, and `Content-Security-Policy` headers.

## Risks / Trade-offs

- **Existing Claude Code users**: Existing tokenless hook entries in `~/.claude/settings.json` will be marked `Outdated` until the user clicks **Reconnect** in Settings.
- **Unlisted apps in Dynamic mode**: Unknown apps without a rule will display `"Active"` instead of their raw window title, trading raw title visibility for privacy against accidental secret disclosure.
