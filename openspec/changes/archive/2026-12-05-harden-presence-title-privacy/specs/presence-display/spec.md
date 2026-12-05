## ADDED Requirements

### Requirement: Window-title text is shared only after opt-in
Title sharing is on for an app when its rule sets `share_window_title` to `true`, or when the rule does not set it (or no rule matches) and `share_window_titles` is `true`. The system SHALL include window-title text in a generated presence only when all of the following hold: title sharing is on for the app; the app's catalog category is `browser`, `productivity`, `design`, `developer` or `media`; the title passes the sensitive-text check; and, for a browser, the window is classified as `Normal`. In every other case `state` SHALL be the category's generic activity. `share_window_titles` SHALL default to `false`, including for settings saved by a version that did not have the field. Editor and IDE presences (file, workspace, language badge) and Claude Code presences are not governed by this setting.

#### Scenario: Settings saved by an earlier version
- **WHEN** the saved settings have no `share_window_titles` field
- **THEN** `share_window_titles` is `false`

#### Scenario: Document title with sharing off
- **WHEN** `share_window_titles` is `false` and the foreground app is a catalog productivity app with window title `Roadmap - <app name>`
- **THEN** `details` is the app name and `state` is `Working`

#### Scenario: Document title with sharing on
- **WHEN** `share_window_titles` is `true` and the foreground app is a catalog productivity app with window title `Roadmap - <app name>`
- **THEN** `state` is `Working on Roadmap`

#### Scenario: Other title-capable categories with sharing off
- **WHEN** `share_window_titles` is `false` and the foreground app is a catalog `design`, `developer` or `media` app whose window title has a subject
- **THEN** `state` is `Designing`, `Developing` or `Playing media`

#### Scenario: Editor presence is unchanged
- **WHEN** `share_window_titles` is `false` and the foreground window title is `main.rs - my-project - Visual Studio Code`
- **THEN** `details` is `Visual Studio Code · my-project` and `state` is `Editing main.rs (Rust)`

### Requirement: Each app can override the title-sharing setting
A rule SHALL carry `share_window_title`: `true`, `false`, or not set. `true` turns title sharing on for that app and `false` turns it off, whatever `share_window_titles` is; not set follows `share_window_titles`. Rules saved by a version without the field SHALL read as not set. The override SHALL NOT lift any other rule: never-title categories, browser windows that are not `Normal`, and sensitive text still withhold the title. When title sharing is on for an app that is not an editor and its rule still has the default text, `state` SHALL be the generated activity whenever there is title text to show.

#### Scenario: App turned on while the setting is off
- **WHEN** `share_window_titles` is `false` and an enabled rule for `firefox.exe` with default text has `share_window_title: true` and the window title is `GitHub — Mozilla Firefox`
- **THEN** `state` is `Browsing GitHub`

#### Scenario: App turned off while the setting is on
- **WHEN** `share_window_titles` is `true` and an enabled rule for `notion.exe` with default text has `share_window_title: false` and the window title is `Roadmap - Notion`
- **THEN** `state` is the rule's own text and contains no title text

#### Scenario: Rule without a choice follows the setting
- **WHEN** `share_window_titles` is `true` and an enabled rule for `notion.exe` with default text does not set `share_window_title` and the window title is `Roadmap - Notion`
- **THEN** `state` is `Working on Roadmap`

#### Scenario: Override does not unlock a locked app
- **WHEN** a rule for `windowsterminal.exe` or `brave.exe` has `share_window_title: true`
- **THEN** no window-title text is published for that app

#### Scenario: Rule with custom text keeps it
- **WHEN** a rule with details `Reading` and state `Quietly` has `share_window_title: true`
- **THEN** `details` and `state` are the rule's text

### Requirement: Terminal, remote-access, mail, chat and security apps never publish title text
The catalog SHALL place terminal emulators and shells in the category `terminal`, SSH, file-transfer and remote-desktop clients in `remote`, and mail clients in `mail`. Apps in the categories `terminal`, `remote`, `mail`, `communication` and `security` SHALL never publish window-title text, in a generated presence or through a rule placeholder, whatever `share_window_titles` is. The generic activities SHALL be `Using the terminal` for `terminal`, `Working on a remote machine` for `remote` and `Checking email` for `mail`. `database`, `data` and `gaming` catalog apps and apps not in the catalog SHALL keep their generic activity in generated presences.

#### Scenario: Terminal window
- **WHEN** `share_window_titles` is `true` and the foreground app is `Windows Terminal` with window title `user@devbox: ~/projects/demo`
- **THEN** `details` is `Windows Terminal` and `state` is `Using the terminal`

#### Scenario: Remote-access client
- **WHEN** `share_window_titles` is `true` and the foreground app is `FileZilla` with window title `sftp://deploy@203.0.113.7 - FileZilla`
- **THEN** `state` is `Working on a remote machine`

#### Scenario: Mail client
- **WHEN** `share_window_titles` is `true` and the foreground app is `Microsoft Outlook` with window title `Inbox - user@example.com - Outlook`
- **THEN** `state` is `Checking email`

#### Scenario: Rule for a terminal with a title placeholder
- **WHEN** an enabled rule for `windowsterminal.exe` has state `{title}` and the window title is `user@devbox: ~/projects/demo`
- **THEN** `{title}` renders as empty text

### Requirement: Sensitive text is never published
Before window-title text is placed in any presence field, the system SHALL check it for sensitive text. Text is sensitive when it contains any of:

- an `@` with a letter or digit directly on both sides (email addresses, `user@host`);
- a `:` directly followed by `/` or `\` (URLs, drive-letter paths, MSYS paths);
- a host followed by a path (`example.com/reset`, `192.168.0.1/login`);
- a UNC path (`\\server\share`);
- a `/` or `~/` that is not preceded by a letter or digit and is followed by a letter, digit, `.` or `_` (Unix paths);
- an IPv4 address.

When the text is sensitive the system SHALL withhold the whole title, not mask part of it: a generated presence SHALL use the category's generic activity, and a rule placeholder SHALL render as empty text.

#### Scenario: Email address in a document title
- **WHEN** `share_window_titles` is `true` and a catalog productivity app has window title `Invoice for user@example.com - <app name>`
- **THEN** `state` is `Working`

#### Scenario: URL shown as the page title
- **WHEN** `share_window_titles` is `true` and `Firefox` has window title `https://intranet.example/reset?token=abc — Mozilla Firefox`
- **THEN** `state` is `Browsing the web`

#### Scenario: Host and path without a scheme
- **WHEN** `share_window_titles` is `true` and `Firefox` has window title `192.168.0.1/login — Mozilla Firefox`
- **THEN** `state` is `Browsing the web`

#### Scenario: Filesystem path in a title
- **WHEN** `share_window_titles` is `true` and a catalog developer app has window title `C:\Users\someone\notes.txt - <app name>` or `~/clients/acme - <app name>`
- **THEN** `state` is `Developing`

#### Scenario: Ordinary titles pass
- **WHEN** the title text is `Roadmap Q3`, `TCP/IP basics` or `A/B testing, 24/7 support`
- **THEN** the text is not sensitive

#### Scenario: Rule placeholder with sensitive text
- **WHEN** a rule with details `Writing {title}` matches a window titled `Draft for user@example.com`
- **THEN** `{title}` renders as empty text

## MODIFIED Requirements

### Requirement: App-first text layout for generated presences
For presences the system generates (catalog apps, apps not in the catalog, IDE windows, and Claude Code live sessions), `details` SHALL be the app name (optionally paired with workspace/project) and `state` SHALL describe the activity. For catalog apps outside the `editor` category and for apps not in the catalog, `state` SHALL be the category's generic activity unless window-title text may be shared (see "Window-title text is shared only after opt-in").

#### Scenario: Browser with a page title and sharing off
- **WHEN** `share_window_titles` is `false` and the foreground app is the catalog app `Firefox` with window title `GitHub — Mozilla Firefox`
- **THEN** `details` is `Firefox` and `state` is `Browsing the web`

#### Scenario: Browser with a page title
- **WHEN** `share_window_titles` is `true` and the foreground app is the catalog app `Firefox` with window title `GitHub — Mozilla Firefox`
- **THEN** `details` is `Firefox` and `state` is `Browsing GitHub`

#### Scenario: App without a useful window title
- **WHEN** the foreground app is a catalog productivity app whose window title is empty or equals the app name
- **THEN** `details` is the app name and `state` is the category's generic activity (for example `Working`)

#### Scenario: App not in the catalog or sensitive category
- **WHEN** the foreground process `my-tool` is not in the catalog, matches no rule, and has window title `Report Q3`
- **THEN** `details` is `my-tool` and `state` is `Active`, whatever `share_window_titles` is
- **AND** `database` and `security` catalog apps report `Active` and `data` catalog apps report `Analyzing data`

#### Scenario: IDE window
- **WHEN** the foreground window title is `main.rs - my-project - Visual Studio Code` and no rule matches
- **THEN** `details` is `Visual Studio Code · my-project` and `state` is `Editing main.rs (Rust)`

#### Scenario: Claude Code live session
- **WHEN** a Claude Code session is active in project `my-project` editing `main.rs` with explicit chat title `Fix bug`, `claude_code_show_chat_title: true`, model `Claude Opus 4.6`, and branch `main`
- **THEN** `details` is `Claude Code · my-project`, `state` is `Editing main.rs · Fix bug`, `large_text` is `Claude Opus 4.6 · main`, and `large_image` resolves to the `claude_code` catalog icon URL (`claude.png`)

### Requirement: Rule presences keep the user's text
For a matching enabled rule, `details` and `state` SHALL be the rule's templates with `{file}` and `{title}` filled in. A `{title}` placeholder is the user's opt-in for that app and does not need `share_window_titles`, but it SHALL render as empty text when the app's category never publishes title text, when the app is a browser whose window is not classified as `Normal`, or when the title contains sensitive text. For an app that is not an editor, `{file}` SHALL NOT carry title text that a generated presence for the same window would withhold. On the shared client, when `details` does not already contain the rule's display name, `details` SHALL be prefixed with `<display name> - `. When the rendered `details` is empty, `details` SHALL be the display name. When the matched application is an IDE or catalog editor (`category == "editor"`) with a recognizable open file, `{file}` SHALL resolve to the parsed filename and `small_image` / `small_text` SHALL carry the detected programming language icon URL and language name while preserving the user's custom `details` and `state`.

#### Scenario: Rule with templates
- **WHEN** a rule with display name `Notes`, details `Writing {title}` and state `Focus mode` matches a window titled `Plan`
- **THEN** `details` is `Notes - Writing Plan` and `state` is `Focus mode`
- **AND** `small_image` and `small_text` are empty

#### Scenario: Rule with a title placeholder and sharing off
- **WHEN** `share_window_titles` is `false` and a rule with details `Writing {title}` matches a window titled `Plan`
- **THEN** `{title}` renders as `Plan`

#### Scenario: Rule for a browser whose private state cannot be determined
- **WHEN** an enabled rule for `brave.exe` has state `{title}` and the window title is `Lab results - Patient Portal - Brave`
- **THEN** `{title}` renders as empty text

#### Scenario: Rule with empty details
- **WHEN** a matching rule with display name `Notes` has empty details and state `Focus mode`
- **THEN** `details` is `Notes` and `state` is `Focus mode`

#### Scenario: Rule with a legacy placeholder
- **WHEN** a matching rule with display name `Notes` has details `Using the computer` or `Usando o computador`
- **THEN** `details` is `Notes`

#### Scenario: Custom VS Code rule keeps text and shows language badge
- **WHEN** an enabled rule for `code.exe` has display name `VScode`, details `Coding`, and state `Working`, and the active window is `App.tsx - Better-Rich-Presence - Visual Studio Code`
- **THEN** `details` is `VScode - Coding`, `state` is `Working`, `large_text` is `VScode`
- **AND** `small_image` resolves to the jsDelivr `react.png` icon URL and `small_text` is `TypeScript`

#### Scenario: Custom Zed rule substitutes parsed filename and shows language badge
- **WHEN** an enabled rule for `zed.exe` has display name `Zed`, details `Hacking {file}`, and state `Focused`, and the active window is `Better-Rich-Presence — engine.rs`
- **THEN** `details` is `Zed - Hacking engine.rs`, `state` is `Focused`
- **AND** `small_image` resolves to the jsDelivr `rust.png` icon URL and `small_text` is `Rust`

#### Scenario: Custom editor rule without a recognized file clears badge
- **WHEN** an enabled custom rule for `code.exe` matches a workspace-only window `my-app - Visual Studio Code`
- **THEN** `small_image` and `small_text` are empty

### Requirement: Disabled rules and sensitive apps suppress presence
When a rule matches the detected process (or one of its aliases) with `enabled: false`, the engine SHALL suppress presence and clear any active Discord activity instead of falling back to default or IDE presence. Additionally, when no enabled rule matches, privacy-sensitive apps (`security` category, password managers, `torbrowser`) and browser windows classified as `Private` SHALL suppress presence. When an enabled rule matches such an app or window, the rule's presence SHALL be published without window-title text. A browser window classified as `Unknown` SHALL NOT suppress presence; it is shown without page-title text.

#### Scenario: User disables an app rule
- **WHEN** a rule for `code.exe` exists with `enabled: false` and `code.exe` is focused
- **THEN** `resolve_window_presence` returns `None` and clears Discord activity

#### Scenario: Password manager or private browsing without an enabled rule
- **WHEN** `1password.exe`, a Firefox window titled `Medical Portal — Mozilla Firefox Private Browsing`, or a Firefox window titled `Portal — Mozilla Firefox — navegação privativa` is focused and no enabled rule matches it
- **THEN** `resolve_window_presence` returns `None` and suppresses Discord presence

#### Scenario: Private window with an enabled rule
- **WHEN** an enabled rule for `firefox.exe` has display name `Firefox`, details `Browsing` and state `{title}`, and the window title is `Medical Portal — Mozilla Firefox Private Browsing`
- **THEN** `details` is `Firefox - Browsing` and `{title}` renders as empty text

#### Scenario: Browser whose private state cannot be determined
- **WHEN** `share_window_titles` is `true`, no rule matches, and the foreground app is `Brave Browser` with window title `Lab results - Patient Portal - Brave`
- **THEN** the presence is published with `details` `Brave Browser` and `state` `Browsing the web`
