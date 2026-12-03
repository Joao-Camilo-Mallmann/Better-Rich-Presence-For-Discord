# Proposal: Security and Privacy Hardening

## Why

A security and privacy audit of Better Rich Presence for Discord identified nine vulnerabilities and privacy leaks across the local HTTP hook receiver, presence engine, browser/app title formatting, Tauri configuration, icon loading, Linux activity detection, terminal logging, and static hosting headers. Addressing these issues together prevents local/browser spoofing, arbitrary local file metadata reads, accidental disclosure of sensitive window titles or prompts on Discord, untrusted binary execution on Linux, and WebView/terminal injection risks.

## What Changes

- **Claude Code hook receiver & metadata hardening**:
  - Require a per-install random hook token (`?token=<token>`), `Content-Type: application/json`, and loopback `Host` header; reject browser `Origin`/`Sec-Fetch-Site` headers; bound body size to 256 KiB, concurrent connections to 16, tracked sessions to 32, and chunked decoding to linear work.
  - Run the localhost HTTP listener only when `claude_code_enabled` is `true` and hooks are installed.
  - Preserve symlinks and restrictive permissions (`0600` on Unix) with unpredictable temporary filenames when updating `~/.claude/settings.json`.
  - Canonicalize `transcript_path` inside the resolved Claude config directory and validate `.git` worktree pointers and regular files before reading metadata.
- **Disabled rule & privacy suppression**:
  - Suppress Discord presence when a matching rule has `enabled: false` instead of falling back to default/IDE presence.
  - Suppress default presence for `security` category apps, Tor Browser, and private/incognito browser windows; replace raw window-title fallbacks for `database`, `data`, and unknown apps with safe generic labels.
  - Default `claude_code_show_chat_title` to `false` and only publish explicit chat titles to Discord (keeping prompt fallbacks local-only).
- **WebView, icon & CDN hardening**:
  - Remove `'unsafe-inline'` from production `script-src` CSP, move dev-only directives to `devCsp`, and remove unused `store:default` capability.
  - Require `https://` for external image URLs, pin jsDelivr asset URLs to `@v<version>`, and load bundled local icons first in `AppIcon`.
  - Replace imperative DOM manipulation in `PresenceCard` with React state.
- **Linux, logging & hosting hardening**:
  - Resolve Linux helper binaries from root-owned trusted system directories instead of `PATH`, and filter `/proc` scans by current UID and `(pid, starttime)`.
  - Strip control characters (including ESC/OSC sequences) from untrusted log strings.
  - Add security headers (`X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`, `Content-Security-Policy`) to `netlify.toml`.

## Impact

- **Backend (`src-tauri/`)**: `Cargo.toml`, `tauri.conf.json`, `capabilities/default.json`, `lib.rs`, `models/types.rs`, `domain/{claude_code,presence,browser}.rs`, `commands/{claude_code,settings}.rs`, `services/{claude_code_config,claude_code_server,claude_code_metadata,engine,app_registry,logger}.rs`, `services/linux/{backends,process}.rs`.
- **Frontend (`src/`)**: `components/{AppIcon,ClaudeCodeSection,PresenceCard}.tsx`.
- **Catalog, Hosting & Docs**: `apps.json`, `netlify.toml`, `docs/Icons.md`, `public/guides/claude-code-discord-status/index.html`.
- **Compatibility**: Users with previously installed tokenless Claude Code hooks will see `Outdated` status and can click **Reconnect** in Settings → Claude Code to write the authenticated hook URL.
