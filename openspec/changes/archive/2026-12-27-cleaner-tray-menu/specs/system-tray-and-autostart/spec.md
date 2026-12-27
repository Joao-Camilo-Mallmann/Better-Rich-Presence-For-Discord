## MODIFIED Requirements

### Requirement: Interactive system tray with live status and Share toggle
The system tray icon SHALL display a tooltip reflecting the current sharing/connection state, restore and unminimize the main window on left-click without opening the context menu, and provide a right-click menu in three groups:

1. `"Open Better Rich Presence"` and a synchronized `"Share on Discord"` check item.
2. Disabled rows: the current state and, while an app is shown on Discord, the lines friends see.
3. `"Quit"`.

The rows SHALL NOT show anything that is not on Discord, and SHALL be cut to 48 characters.

#### Scenario: Left-clicking the tray icon
- **WHEN** the user left-clicks the tray icon while the main window is hidden or minimized
- **THEN** the main window is unminimized, shown, and focused
- **AND** the context menu does not pop up

#### Scenario: Toggling Share on Discord from the tray
- **WHEN** the user clicks `"Share on Discord"` in the tray menu
- **THEN** `global_enabled` is toggled and persisted
- **AND** the tray status, tooltip, and open UI window update immediately

#### Scenario: Share cannot be saved from the tray
- **WHEN** the user clicks `"Share on Discord"` and the settings file cannot be written
- **THEN** the check mark goes back to the state that is in effect

#### Scenario: An app is shown on Discord
- **WHEN** Discord shows "Visual Studio Code · my-project" and "Editing App.tsx (TypeScript)"
- **THEN** the menu shows "Live on Discord" with these two lines below it

#### Scenario: Share turned on again
- **WHEN** sharing is turned on and the activity was not sent to Discord yet
- **THEN** the menu shows the state only, and the activity once it was sent

#### Scenario: Friends see nothing
- **WHEN** sharing is off, a game pauses presence, Discord is not connected, or no app is shown
- **THEN** the menu shows only the state

### Requirement: Update item in the tray menu
The tray menu SHALL show "Update available: v<version>" right above `"Quit"`, only while an update is available. Selecting it SHALL restore the main window and show the update banner, even if it was dismissed.

#### Scenario: Update found while hidden
- **WHEN** an update is found while the window is hidden
- **THEN** the tray menu shows the update item without opening the window

#### Scenario: No update
- **WHEN** no update is available
- **THEN** the tray menu has no update item
