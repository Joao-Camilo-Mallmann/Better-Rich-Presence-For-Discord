## MODIFIED Requirements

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

## ADDED Requirements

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
