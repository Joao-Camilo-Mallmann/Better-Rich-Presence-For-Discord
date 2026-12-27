# presence-display Specification

## Purpose
Defines what the Discord activity contains for each presence source (text layout, status text, images, activity name) and how the in-app Status Preview mirrors what Discord shows, so users see the same presence in both places.
## Requirements
### Requirement: Activity name comes from the Discord application
The system SHALL NOT send an activity name override. The bold title of the activity is the registered name of the Discord application whose client ID is in use. Every presence SHALL carry that name as its `activity_name`.

#### Scenario: Catalog app on the shared client
- **WHEN** a presence is published for any app that uses the shared default client ID
- **THEN** the activity payload has no `name` field
- **AND** the presence's `activity_name` is `Better Rich Presence`

#### Scenario: App with its own Discord application
- **WHEN** a presence is published with a client ID other than the default and Discord's application lookup returns a name
- **THEN** the presence's `activity_name` is that returned name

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

### Requirement: Member-list status shows the details line
Every activity the system sends SHALL set the status display type to `details`, so Discord's member and friends lists show the `details` text after the activity verb instead of the application name.

#### Scenario: Status text for a catalog app
- **WHEN** the presence for `Firefox` is published on the shared client
- **THEN** the activity payload sets `status_display_type` to the value for `details`
- **AND** member lists read `Playing Firefox`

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

### Requirement: Large image tooltip names the app
The large image text SHALL be the app name for generated and rule presences, and `Idle` for the idle presence.

#### Scenario: Tooltip for a catalog app
- **WHEN** the presence for `Firefox` is published
- **THEN** the large image text is `Firefox`

### Requirement: Presence updates include every visible field
The system SHALL skip a Discord update only when every presence field except the timestamp is unchanged.

#### Scenario: Only the image text changes
- **WHEN** a new presence differs from the current one only in its large image text
- **THEN** the system sends the new presence to Discord

### Requirement: Default and idle presence text is English
When a presence is shown and no app has been seen yet, it SHALL read `Browsing the PC` / `Just chilling...`. While nothing is sent to Discord, no presence SHALL be reported to the window or the tray. The idle presence SHALL use `Idle` as its state and image text, and the user's idle message as `details`.

#### Scenario: Idle presence text
- **WHEN** the user goes idle with idle message `Away`
- **THEN** `details` is `Away`, `state` is `Idle` and the large image text is `Idle`

#### Scenario: Hidden app
- **WHEN** a hidden app comes to the front and the activity is cleared
- **THEN** the window and the tray are told that nothing is shown

### Requirement: Status Preview mirrors the Discord activity
The Status Preview SHALL render the presence the way Discord does: the large image from the same URL (with an optional small-image corner badge and tooltip when present), `activity_name` as the bold title, then `details`, `state`, and the elapsed timer. Above the card body it SHALL show the member-list line `Playing <details>`.

#### Scenario: Preview for a catalog app
- **WHEN** the current presence is `Firefox` / `Browsing GitHub` on the shared client
- **THEN** the preview's bold title is `Better Rich Presence`
- **AND** its lines are `Firefox`, `Browsing GitHub` and the elapsed timer
- **AND** its member-list line reads `Playing Firefox`

#### Scenario: Preview with a small image badge
- **WHEN** the current presence includes a non-empty `small_image` and `small_text`
- **THEN** the preview renders the small image as a circular corner badge on the large image with `small_text` as its tooltip

### Requirement: Presence stays current while Rich Presence is off
While the global switch is off, the system SHALL keep building the presence for the foreground app and publish it to the frontend without sending it to Discord. Turning the switch on SHALL send the latest presence.

#### Scenario: App changes while switched off
- **WHEN** the global switch is off and the foreground app changes to `Firefox`
- **THEN** the frontend receives the `Firefox` presence and Discord receives nothing
- **AND** when the switch is turned on, Discord receives the `Firefox` presence

### Requirement: Explicit session timestamps are preserved on the shared client
When a presence source supplies a non-zero start timestamp (such as a Claude Code session start time or an IDE workspace start time), the engine SHALL preserve that timestamp instead of replacing it with the previous app's timestamp on the shared client.

#### Scenario: Switching from a browser to a Claude Code session
- **WHEN** the current presence is `Firefox` on the shared client with an earlier timestamp
- **AND** a Claude Code session starts at timestamp `T`
- **THEN** the published Claude Code presence uses timestamp `T`

#### Scenario: Tool changes within the same Claude Code session
- **WHEN** the same Claude Code session moves from `Thinking` to `Editing main.rs`
- **THEN** the session's start timestamp `T` is preserved

### Requirement: Small image resolution on the shared client
On the shared client, `small_image` SHALL resolve HTTP(S) URLs via `discord_image_url`, resolve catalog IDs or executables to their catalog icon URL, and resolve empty, placeholder, or unknown values to an empty string (never falling back to the Better Rich Presence logo).

#### Scenario: Language icon URL in small_image
- **WHEN** an IDE presence sets `small_image` to the Rust language icon URL (GitHub Raw form) on the shared client
- **THEN** `small_image` resolves to the jsDelivr `rust.png` URL

#### Scenario: Unknown small_image on the shared client
- **WHEN** a presence sets `small_image` to `"unknown-key"` on the shared client
- **THEN** `small_image` resolves to an empty string

### Requirement: Presence is kept while the app's own window has focus
The app SHALL keep the current presence and Status Preview unchanged while its own window has focus. Focusing the app's window SHALL NOT clear the presence or restart the settle delay for the application shown before.

#### Scenario: Opening the app while an editor is shown
- **WHEN** the presence shows Visual Studio Code and the user focuses the Better Rich Presence window
- **THEN** the presence and the Status Preview keep showing Visual Studio Code

#### Scenario: Returning to the same application
- **WHEN** the user goes from Visual Studio Code to the Better Rich Presence window and back to the same Visual Studio Code window
- **THEN** no presence update is sent and the elapsed time keeps counting

#### Scenario: Max Priority Mode with the rule app running
- **WHEN** Max Priority Mode shows a rule app with its file and workspace and the user focuses the Better Rich Presence window
- **THEN** the presence keeps the file and workspace instead of falling back to the app name alone

#### Scenario: Switching to another application afterwards
- **WHEN** the user goes from the Better Rich Presence window to a different application
- **THEN** the presence switches to that application as usual

#### Scenario: Focus is really lost
- **WHEN** no window has focus and the focused window is not the app's own
- **THEN** the presence is cleared as before

### Requirement: Titles that repeat the process name are ignored
When the detected window title is only the detected process name (compared case-insensitively, ignoring surrounding whitespace and a trailing `.exe` on either side), the system SHALL build the presence as if the window had no title. A title that contains anything beyond the process name SHALL be used unchanged.

#### Scenario: Editor detected without a real title
- **WHEN** the detected process is `code`, the detected title is `code`, and no rule with custom text matches
- **THEN** `details` is `Visual Studio Code` and `state` is `Active`
- **AND** `small_image` and `small_text` are empty

#### Scenario: Windows executable name as title
- **WHEN** the detected process is `Code.exe` and the detected title is `code.exe`
- **THEN** the presence is built as if the window had no title

#### Scenario: App not in the catalog without a real title
- **WHEN** the detected process `my-tool` is not in the catalog, matches no rule, and the detected title is `my-tool`
- **THEN** `state` is `Active`

#### Scenario: Rule template with a title placeholder
- **WHEN** a rule with details `Writing {title}` matches process `notes` and the detected title is `notes`
- **THEN** `{title}` renders as empty text

#### Scenario: Browser fork without a real title
- **WHEN** the detected process is `chromium`, its executable path is `/opt/helium/chromium`, and the detected title is `chromium`
- **THEN** the app is identified as Helium from the executable path

#### Scenario: Real title is kept
- **WHEN** the detected process is `code` and the detected title is `main.rs - code - Visual Studio Code`
- **THEN** the title is used unchanged and the presence shows the file, workspace, and language badge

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
A rule SHALL carry `share_window_title`: `true`, `false`, or not set. `true` turns title sharing on for that app and `false` turns it off, whatever `share_window_titles` is; not set follows `share_window_titles`. Rules saved by a version without the field SHALL read as not set. The override SHALL NOT lift any other rule: never-title categories, browser windows that are not `Normal`, and sensitive text still withhold the title. A rule has the default text when its first line is empty or the app's name and its second line is empty or `Working`. For an app that is not an editor, `state` of such a rule SHALL be the generated activity, with title text only when title sharing is on for the app.

#### Scenario: App turned on while the setting is off
- **WHEN** `share_window_titles` is `false` and an enabled rule for `firefox.exe` with default text has `share_window_title: true` and the window title is `GitHub — Mozilla Firefox`
- **THEN** `state` is `Browsing GitHub`

#### Scenario: App turned off while the setting is on
- **WHEN** `share_window_titles` is `true` and an enabled rule for `notion.exe` with default text has `share_window_title: false` and the window title is `Roadmap - Notion`
- **THEN** `state` is `Working` and contains no title text

#### Scenario: Rule without a choice follows the setting
- **WHEN** `share_window_titles` is `true` and an enabled rule for `notion.exe` with default text does not set `share_window_title` and the window title is `Roadmap - Notion`
- **THEN** `state` is `Working on Roadmap`

#### Scenario: Override does not unlock a locked app
- **WHEN** a rule for `windowsterminal.exe` or `brave.exe` has `share_window_title: true`
- **THEN** no window-title text is published for that app

#### Scenario: Rule with custom text keeps it
- **WHEN** a rule with details `Reading` and state `Quietly` has `share_window_title: true`
- **THEN** `details` and `state` are the rule's text

#### Scenario: App added and never edited
- **WHEN** a media player has an enabled rule with empty text lines and title sharing is off
- **THEN** `details` is the app's name and `state` is `Playing media`

#### Scenario: Only a first line of the user's own
- **WHEN** a rule has details `Reading` and an empty second line
- **THEN** `state` is empty

### Requirement: Terminal, remote-access, mail, chat and security apps never publish title text
The catalog SHALL place terminal emulators and shells in the category `terminal`, SSH, file-transfer and remote-desktop clients in `remote`, mail clients in `mail`, and game stores and launchers in `gaming`. Apps in the categories `terminal`, `remote`, `mail`, `communication`, `gaming` and `security` SHALL never publish window-title text, in a generated presence or through a rule placeholder, whatever `share_window_titles` is. The generic activities SHALL be `Using the terminal` for `terminal`, `Working on a remote machine` for `remote` `Checking email` for `mail` and `Browsing games` for `gaming`. `database` and `data` catalog apps and apps not in the catalog SHALL keep their generic activity in generated presences.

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

#### Scenario: Game launcher
- **WHEN** `share_window_titles` is `true` and the foreground app is `Steam`, whose chat window has a friend's name as its title
- **THEN** `details` is `Steam` and `state` is `Browsing games`

#### Scenario: Rule for a game launcher with a title placeholder
- **WHEN** an enabled rule for `steam.exe` has state `{title}`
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

### Requirement: Editor names are never a path or a computer
A file or workspace name read from an editor's window title SHALL be left out when it holds a folder path, an address or a computer name such as `user@host`. A file with a known language keeps its name.

#### Scenario: Default title of Emacs
- **WHEN** Emacs is in front with the title `emacs@<computer>`
- **THEN** the presence names Emacs and not the computer

#### Scenario: Folder path in the title
- **WHEN** an editor's title holds the full path of a folder
- **THEN** the path is not shown

#### Scenario: File name that looks like an address
- **WHEN** the open file is `logo@2x.ts`
- **THEN** the presence reads `Editing logo@2x.ts (TypeScript)`

### Requirement: Store apps are known by their own program
On Windows, a focused Microsoft Store app SHALL be identified by the program that draws its content, and not by the Windows program that frames the windows of all Store apps, so that the entry "Add app" offers for it applies.

#### Scenario: Store app switched off in the list
- **WHEN** a Store app that the user switched off in the list is in front
- **THEN** nothing is shown on Discord

### Requirement: Media text names what is playing
When title sharing is on for a media app, its automatic text SHALL read `Playing` followed by the title without the app's own name. For Spotify, whose title is the artist and the song, the whole title SHALL be used, and its idle titles (`Spotify`, `Spotify Free`, `Spotify Premium`) SHALL give `Playing media`.

#### Scenario: A song in Spotify
- **WHEN** title sharing is on for Spotify and its window title is `Artist - Song`
- **THEN** `state` is `Playing Artist - Song`

#### Scenario: A file in VLC
- **WHEN** title sharing is on for VLC and its window title is `song.mp3 - VLC media player`
- **THEN** `state` is `Playing song.mp3`

#### Scenario: Nothing plays in Spotify
- **WHEN** title sharing is on for Spotify and its window title is `Spotify Premium`
- **THEN** `state` is `Playing media`

### Requirement: A name the user gave an app is shown
When an enabled rule's name is not the one the app came with (its catalog name, or a name made from its process name), `details` and `large_text` SHALL use the rule's name, also for editors that show file and workspace.

#### Scenario: Renamed editor
- **WHEN** the rule for `code.exe` was renamed to `Work` and has the default text, and the window title is `main.rs - my-project - Visual Studio Code`
- **THEN** `details` is `Work · my-project`, `state` is `Editing main.rs (Rust)` and `large_text` is `Work`

#### Scenario: Name that came with the app
- **WHEN** the rule for `code.exe` is named `Visual Studio Code` and the window title is `main.rs - my-project - VSCodium`
- **THEN** `details` is `VSCodium · my-project`

