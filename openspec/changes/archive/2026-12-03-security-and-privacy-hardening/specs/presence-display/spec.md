## MODIFIED Requirements

### Requirement: App-first text layout for generated presences
For presences the system generates (catalog apps, apps not in the catalog, IDE windows, and Claude Code live sessions), `details` SHALL be the app name (optionally paired with workspace/project) and `state` SHALL describe the activity without leaking raw window titles for `security`, `database`, `data`, or unlisted generic apps.

#### Scenario: Browser with a page title
- **WHEN** the foreground app is the catalog app `Firefox` with window title `GitHub - Mozilla Firefox`
- **THEN** `details` is `Firefox` and `state` is `Browsing GitHub`

#### Scenario: App without a useful window title
- **WHEN** the foreground app is a catalog productivity app whose window title is empty or equals the app name
- **THEN** `details` is the app name and `state` is the category's generic activity (for example `Working`)

#### Scenario: App not in the catalog or sensitive category
- **WHEN** the foreground process `my-tool` is not in the catalog, matches no rule, and has window title `Report Q3`
- **THEN** `details` is `my-tool` and `state` is `Active`
- **AND** `database` and `security` catalog apps report `Active` and `data` catalog apps report `Analyzing data`

#### Scenario: IDE window
- **WHEN** the foreground window title is `main.rs - my-project - Visual Studio Code` and no rule matches
- **THEN** `details` is `Visual Studio Code · my-project` and `state` is `Editing main.rs (Rust)`

#### Scenario: Claude Code live session
- **WHEN** a Claude Code session is active in project `my-project` editing `main.rs` with explicit chat title `Fix bug`, `claude_code_show_chat_title: true`, model `Claude Opus 4.6`, and branch `main`
- **THEN** `details` is `Claude Code · my-project`, `state` is `Editing main.rs · Fix bug`, `large_text` is `Claude Opus 4.6 · main`, and `large_image` resolves to the `claude_code` catalog icon URL (`claude.png`)

### Requirement: Only images Discord can render
On the shared client, every large image SHALL be an HTTPS URL, because that Discord application has no uploaded art assets. Cleartext `http://` URLs SHALL be rejected. A non-URL value SHALL resolve to the icon of the catalog app whose id or executable matches it, else to the Better Rich Presence logo URL pinned to the package release tag (`@v<version>`). Empty, `auto` and `default` SHALL resolve to the detected app's icon, else the logo URL.

#### Scenario: Catalog app with an icon
- **WHEN** the detected app has an `icon_url`
- **THEN** the large image is that URL with the jsDelivr rewrite applied pinned to `@v<version>`

#### Scenario: Catalog app without an icon
- **WHEN** the detected app has no `icon_url`
- **THEN** the large image is the Better Rich Presence logo URL pinned to `@v<version>`

#### Scenario: Cleartext HTTP image URL on shared client
- **WHEN** a rule's `large_image` is `http://example.com/icon.png` on the shared client
- **THEN** the engine rejects the cleartext HTTP URL and falls back to the Better Rich Presence logo URL

#### Scenario: Rule with a catalog id as image
- **WHEN** a matching rule's image is the plain string `firefox`
- **THEN** the large image is the Firefox catalog icon URL

#### Scenario: Idle presence
- **WHEN** the idle presence is published
- **THEN** the large image is the Better Rich Presence logo URL

#### Scenario: Asset key on an app's own Discord application
- **WHEN** a presence uses a client ID other than the default and its image is a key that matches no catalog app
- **THEN** the key is sent unchanged, because that application may have uploaded the asset

## ADDED Requirements

### Requirement: Disabled rules and sensitive apps suppress presence
When a rule matches the detected process (or one of its aliases) with `enabled: false`, the engine SHALL suppress presence and clear any active Discord activity instead of falling back to default or IDE presence. Additionally, when no enabled rule explicitly opts in, privacy-sensitive apps (`security` category, password managers, `torbrowser`) and private/incognito browser windows SHALL suppress presence.

#### Scenario: User disables an app rule
- **WHEN** a rule for `code.exe` exists with `enabled: false` and `code.exe` is focused
- **THEN** `resolve_window_presence` returns `None` and clears Discord activity

#### Scenario: Password manager or private browsing without an enabled rule
- **WHEN** `1password.exe` or a browser window titled `Medical Portal — Mozilla Firefox Private Browsing` is focused and no enabled rule matches it
- **THEN** `resolve_window_presence` returns `None` and suppresses Discord presence
