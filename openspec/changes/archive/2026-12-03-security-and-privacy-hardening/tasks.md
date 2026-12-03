## 1. Claude Code Hook Receiver, Config & Metadata Hardening

- [x] 1.1 Add `getrandom = "0.3"` to `src-tauri/Cargo.toml`
- [x] 1.2 Generate/validate per-install hook token, write `?token=<token>` in `claude_code_config.rs`, mark tokenless URLs `Outdated`, and harden `write_json_atomic` (symlinks, unpredictable temp filename, `0600` permissions)
- [x] 1.3 Authenticate `/hooks/claude-code`, reject `Origin`/`Sec-Fetch-Site`/non-loopback `Host`/non-JSON `Content-Type`, bound body (256 KiB) and connections (16), linearize chunked decoding, and manage listener lifecycle via `ClaudeServerManager`
- [x] 1.4 Canonicalize and validate `transcript_path` and `.git` worktree paths as regular files in `claude_code_metadata.rs`
- [x] 1.5 Cap `ClaudeSessionTracker::sessions` to 32, persist `claude_code_hook_token` in `lib.rs`, and sync server lifecycle on startup/connect/disconnect/settings updates

## 2. Disabled Rules, Privacy Suppression & Engine State

- [x] 2.1 Suppress presence when any matching rule has `enabled: false` (`is_disabled_by_rule`), wire `rule.client_id`, bound `client_cache`, and clear UI state on `None`
- [x] 2.2 Immediately re-evaluate window presence on `ClaudeCodeConfigChanged` and check `claude_code_enabled` before tracking incoming hook events
- [x] 2.3 Suppress private/incognito/Tor browser titles (`is_private_browsing_title`), suppress default presence for privacy-sensitive apps (`is_privacy_sensitive_app`), and use safe generic labels for `security`, `database`, `data`, and unknown apps in `format_app_presence`
- [x] 2.4 Default `claude_code_show_chat_title` to `false` and restrict Discord `state_text_rich` to explicit titles only; translate `"Excel (Análise de Dados)"` in `apps.json`

## 3. Tauri CSP, Capabilities, Icons & Frontend

- [x] 3.1 Split production `csp` (no `'unsafe-inline'` in `script-src`) from `devCsp` in `src-tauri/tauri.conf.json`, and remove unused `store:default` from `src-tauri/capabilities/default.json`
- [x] 3.2 Restrict `is_image_url` to `https://` and pin `JSDELIVR_BASE` / `LOGO_IMAGE_URL` to `@v<CARGO_PKG_VERSION>` in `domain/presence.rs`
- [x] 3.3 Update `AppIcon.tsx` to load bundled local icons first and reject `http://`, update `ClaudeCodeSection.tsx` stopped label, and replace imperative DOM mutation in `PresenceCard.tsx` with React state

## 4. Linux, Logging & Hosting Hardening

- [x] 4.1 Resolve Linux helper binaries from root-owned trusted system directories in `backends.rs`
- [x] 4.2 Filter `ProcessScanner` to current UID and key cache by `(pid, starttime)` in `process.rs`
- [x] 4.3 Strip control characters via `sanitize_log_text` in `logger.rs`
- [x] 4.4 Add security headers (`X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`, `Content-Security-Policy`) to `netlify.toml`

## 5. Verification

- [x] 5.1 Run `cargo test` in `src-tauri/` (without and with `DISCORD_CLIENT_ID`)
- [x] 5.2 Run `bun run compiler:check`, `bun run build`, and `node scripts/check-release.mjs`
- [x] 5.3 Review `git diff` for secrets, personal data, non-English strings, or AI attribution

## 6. Documentation

- [x] 6.1 Update `docs/Icons.md` and `public/guides/claude-code-discord-status/index.html` for local-first `AppIcon`, `@v<version>` jsDelivr pinning, and `claude_code_show_chat_title` default
- [x] 6.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (N/A — no conventions or workflows changed)
