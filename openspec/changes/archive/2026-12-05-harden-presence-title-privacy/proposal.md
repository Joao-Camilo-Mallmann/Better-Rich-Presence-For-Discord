## Why

A security review found that the app publishes window-title text to Discord by default, where every member of a shared server can read it. Titles routinely hold personal data: `Inbox - user@example.com - Outlook` becomes `Working on Inbox - user@example.com`, a terminal titled `user@devbox: ~/projects/demo` becomes `Developing user@devbox: ~/projects/demo`, and a Gmail tab publishes the account address.

The same review found that private-window suppression does not hold. It matches English substrings of the window title, but Chrome, Chromium and Brave title a private window exactly like a normal one (verified in their source), and Firefox localizes its suffix (`Page — Mozilla Firefox — navegação privativa` in pt-BR). The suppression is also skipped whenever a rule matches the browser, and `{title}` inserts the raw title of a private window. The test and spec sample `Admin - Google Chrome (Incognito)` is a title Chrome never produces.

## What Changes

- **BREAKING**: generated presences no longer contain window-title text by default. A new setting `share_window_titles` (default `false`) turns it on. After the update, `Browsing GitHub` reads `Browsing the web` and `Working on Roadmap` reads `Working` until the user opts in. Editor and IDE presences (file, workspace, language badge) are unchanged.
- Terminals, SSH/SFTP/remote-desktop tools, mail clients, chat apps and security apps never publish title text, whatever the setting. The catalog gets `terminal`, `remote` and `mail` categories for the first three.
- Title text that contains an email address, `user@host`, a URL, a filesystem path or an IP address is never published: the presence falls back to the generic activity.
- Private-window detection becomes per-browser and fails closed. A browser window is `Normal`, `Private` or `Unknown`; page titles are published only for `Normal`. Browsers that cannot signal a private window in their title (Chrome, Chromium, Brave, Vivaldi, Opera, Opera GX, Helium, Arc, Safari, any unknown browser) are always `Unknown` and never publish a page title.
- The checks apply on every path, including matched rules. A rule's `{title}` stays the user's per-app opt-in and does not need the new setting, but it renders empty for the never-title apps, for a browser window that is not `Normal`, and for sensitive text. `{file}` follows the same rules as a generated presence for apps that are not editors.
- The hand-written private-window samples in `browser.rs` and the `browser-detection` spec are replaced with real title formats, scrubbed.
- Settings gets a Privacy group with the opt-in switch and help text that says what is shared and who can see it.
- Each app in the Apps tab can override that switch: follow Settings, always show its title, or never show it. The choice is not offered for the never-title apps or for browsers that cannot signal private windows.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `presence-display`: generated presences carry title text only after opt-in; title-free categories; sensitive-text check; rule placeholders follow the same checks; private and undeterminable browser windows.
- `browser-detection`: per-browser private-window classification that fails closed; real title samples replace the invented one.
- `main-window`: Privacy group in the Settings view with the `share_window_titles` switch.

## Impact

- **Backend (Rust)**: new pure module `domain/title_privacy.rs`; `domain/browser.rs` (classification); `services/app_registry.rs` (`format_app_presence`); `services/engine.rs` (fallback and rule paths); `models/types.rs` (`Settings.share_window_titles`).
- **Frontend contract**: the `Settings` payload gains `share_window_titles: boolean` (`get_settings`, `update_settings`, `settings-updated`) and the `AppRule` payload gains `share_window_title: boolean | null` (`get_app_rules`, `add_app_rule`, `update_app_rule`). No command or event names change.
- **Frontend (React)**: `src/types.ts`, `src/pages/Settings.tsx`, `src/components/AppRuleCard.tsx`.
- **Catalog**: `apps.json` category changes for terminals, remote tools and mail clients. No entries added or removed.
- **Docs**: `README.md`, `CONTRIBUTING.md` (category list), `CHANGELOG.md`, guides and landing page where they describe page titles or private windows.
- **Dependencies, permissions, network**: none added.
