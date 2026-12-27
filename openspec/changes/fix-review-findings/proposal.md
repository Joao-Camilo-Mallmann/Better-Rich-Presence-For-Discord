## Why

A review of the merged Apps screen, Settings and Now view found controls that act on the wrong app, text that disappears without a word, and statements that are not true. One of them concerns privacy: when the settings file cannot be written, turning Share off can leave the last status on Discord, and turning it off again does not clear it.

## What Changes

- The second click of a double click does nothing when the list moved in between. Before, a double click on Done could switch another app off.
- Text typed in an app's editor stays when its row is closed or the list is searched. A closed row with such text says so.
- The app's fonts ship with the app. The window's security rules always blocked the ones from Google Fonts, so the installed app showed a system font.
- A settings change that cannot be saved is dropped as a whole, with the system's login entry, and reported, also for the Share switch and the presence mode. Turning Share off can then be tried again.
- Settings: a control that gets focus scrolls clear of the save bar. A failed save no longer blames the Application ID.
- Keyboard focus stays in the list after Remove, after typing a position, and after moving an app to the top or the bottom. A placeholder can be added to First line with the keyboard.
- The Now view no longer shows an invented profile, and dims the card while Discord is not connected.
- The editor says that Discord shows a game by itself only when the file name is enough to know it. For a name that games share with other programs, such as `java.exe`, it says that some games use it.
- README, guides, landing page and contributor documents: wrong statements corrected.

A second review, of whole user journeys before the release of 1.2.0, added:

- The Now view says that friends see nothing while the app in front is hidden. It showed the text "Browsing the PC", as if hiding did not work.
- Waiting for Discord ends after a few seconds. The library waits forever when Discord refuses an activity, which stopped every later update and clear until the app was restarted.
- A computer name or a folder path in an editor's title is not shown.
- On Windows, a Store app is known by its own program, so its entry in the list applies.
- After sleep, missed detection polls are skipped. They all ran at once.
- The window listens for changes before it asks for the current state.
- Settings are saved one after the other, so a save that fails does not undo a later one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `main-window`: the behavior above, as added requirements.
- `presence-display`: nothing is reported while nothing is shown; names from editor titles; Store apps.
- `discord-connection`: requests that Discord does not answer.

Two scenarios in `redesign-apps-screen`, which is not archived yet, are corrected there: "Click still opens the editor" and "Game that Discord shows by itself".

## Impact

- **Backend:** `application/state.rs`, `infrastructure/store.rs`, `domain/games.rs`, `domain/rule_preview.rs`. The answer of the read-only command `preview_app_rule` gets one more field, `may_be_a_game`. The event `presence-updated` can carry `null`, which `get_current_presence` already could.
- **Frontend:** `AppList.tsx`, `AppRuleCard.tsx`, `AppRuleEditor.tsx`, `PresenceCard.tsx`, `Apps.tsx`, `Dashboard.tsx`, `Settings.tsx`, `App.tsx`, `globals.css`.
- **Dependencies:** `@fontsource-variable/inter` and `@fontsource-variable/space-grotesk`, pinned, SIL Open Font License 1.1. They hold only font files and CSS. The reason is that the app must not ask a server for its fonts: the security rules forbid it, and it would tell Google when the app is opened.
- **Network, permissions, saved data:** no new request or permission, and no change of the saved format.
