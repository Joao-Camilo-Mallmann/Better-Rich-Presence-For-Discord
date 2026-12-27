## ADDED Requirements

### Requirement: A double click acts once
When the Apps view changes after a click, the second click of a double click SHALL NOT act on the control that is under the pointer by then. A quick second click on the same control SHALL still work.

#### Scenario: Double click on Done
- **WHEN** the user double-clicks Done in an app's editor and another app's switch moves under the pointer
- **THEN** the editor closes and no app is switched on or off

#### Scenario: Double click on the arrow
- **WHEN** the user double-clicks an app's "Move up"
- **THEN** the app moves up and does not move back

#### Scenario: Double click in "Add app"
- **WHEN** the user double-clicks an app in "Add app" and a switch of the list is under the pointer when it closes
- **THEN** the app is added and no app is switched on or off

### Requirement: Unsaved text of an app is kept
Text typed in an app's editor SHALL stay until the user selects Save, Cancel or Remove, or closes the app. Closing the row or searching the list SHALL NOT discard it. A closed row with unsaved text SHALL say so.

#### Scenario: Row closed while editing
- **WHEN** the user types in an app's editor, clicks its row to close it and clicks it again
- **THEN** the closed row says that changes are not saved, and the typed text is there when it opens

#### Scenario: Searching while editing
- **WHEN** the user types in an app's editor, searches the list for another app and clears the search
- **THEN** the editor is open with the typed text

### Requirement: Focus stays in the list
After an app is removed, moved to either end, or given a typed position, keyboard focus SHALL stay on that app or go to its neighbor, or to "Add app" when the list is empty.

#### Scenario: Remove
- **WHEN** the user removes an app with the keyboard
- **THEN** focus is on the app that took its place, or on the one before it

#### Scenario: Move to the top
- **WHEN** the user presses "Move up" on the second app
- **THEN** the app is first and its row has focus

#### Scenario: Typed position
- **WHEN** the user types a position and presses Enter, or presses Escape
- **THEN** focus is on that app's position button

#### Scenario: Searching while an app is removed
- **WHEN** the user types in the search before the removal is done
- **THEN** focus stays in the search

### Requirement: Placeholders by keyboard
The placeholder button SHALL add to the line the user last typed in or clicked. Passing over a line with Tab SHALL NOT change that.

#### Scenario: First line
- **WHEN** the user types in First line, presses Tab until the placeholder button has focus and presses Enter
- **THEN** the placeholder is added to First line

#### Scenario: Row closed in between
- **WHEN** the user types in First line, closes the row, opens it again and adds a placeholder
- **THEN** the placeholder is added to First line

### Requirement: The window uses its own fonts
The window SHALL use the fonts of the design system from files that ship with the app, without a network request.

#### Scenario: No internet
- **WHEN** the installed app opens without a network connection
- **THEN** its text is in Space Grotesk and Inter

### Requirement: Failed saves of settings change nothing
When a setting cannot be saved, the system SHALL keep the previous settings, and the window SHALL say so. This includes the Share switch and the presence mode.

#### Scenario: Share cannot be saved as off
- **WHEN** the user turns Share off and the settings file cannot be written
- **THEN** the switch is on again, the window says that sharing is still on, and turning it off later clears the status on Discord

#### Scenario: Settings cannot be saved
- **WHEN** the user selects "Save changes" and the settings file cannot be written
- **THEN** the view says that nothing was changed, without naming a setting as the cause, and "Start on login" is as before in the system too

#### Scenario: Another change while a save is still running
- **WHEN** a save that turns on Start on login fails after the user already changed another setting
- **THEN** Start on login in the system is the same as in the saved settings

#### Scenario: Message out of date
- **WHEN** the window says that Share could not be saved as off and sharing is then turned off from the tray
- **THEN** the message goes away

### Requirement: Focused settings are visible
A control in the Settings view that gets keyboard focus SHALL NOT be covered by the save bar.

#### Scenario: Tab through the view
- **WHEN** the user presses Tab through all settings at 420x720
- **THEN** each control with focus is in view above the bar

### Requirement: The Now view shows nothing invented
The Now view SHALL NOT show a name or status text that is not the user's. While Discord is not connected or sharing is off, the card SHALL be dimmed and a note SHALL say that friends see nothing.

#### Scenario: Discord is closed
- **WHEN** Discord is not running
- **THEN** the card is dimmed, has no custom status, and the note says that friends see nothing until Discord is open

#### Scenario: Nothing is shown on Discord
- **WHEN** Discord is connected and sharing is on, and the app in front is hidden or no app has been seen yet
- **THEN** the Now view says that friends see nothing right now in place of the card, and shows no status text

### Requirement: The first state of the window is complete
The window SHALL listen for changes before it asks for the current state, so that a change in between is not lost.

#### Scenario: Discord connects while the window loads
- **WHEN** Discord connects after the window asked for the state and before it has the answer
- **THEN** the window shows that Discord is connected

### Requirement: File names that games share
The editor SHALL say that Discord shows a game by itself only when the file name alone identifies the game. When games use the name together with a folder or an argument, the editor SHALL keep the preview and say that some games use this file name.

#### Scenario: Java
- **WHEN** "Let Discord show my games" is on and the user opens the editor of `java.exe`
- **THEN** the preview and the text choice are shown, with a note that some games use this file name

#### Scenario: Rocket League
- **WHEN** "Let Discord show my games" is on and the user opens the editor of `rocketleague.exe`
- **THEN** the editor says that Discord shows the game by itself
