## MODIFIED Requirements

### Requirement: Apps view
The Apps view SHALL list the configured apps in priority order, including the Claude Code entry. Each row shows the position, icon, name, a one-line preview of both presence lines, move up and down controls, an enable switch and an edit control. The Claude Code entry has no edit or delete control. The view SHALL state that list order sets priority, including over Claude Code sessions. While the list is not filtered, the user SHALL be able to move an app by dragging its card from anywhere on the row, by the move up and down controls, by typing a new position, and by pressing Alt+Up or Alt+Down while the row has focus, in both presence modes.

#### Scenario: Add an app
- **WHEN** the user selects "Add app" and picks a running app
- **THEN** the app is added to the end of the list with default presence lines

#### Scenario: Search
- **WHEN** the user types in the search field
- **THEN** only apps whose name or process name contains the text are listed, and reordering (including dragging) is disabled until the search is cleared

#### Scenario: No apps yet
- **WHEN** no apps are configured
- **THEN** the view explains that apps added here are shown on Discord while in use, and offers "Add app"

#### Scenario: Claude Code entry
- **WHEN** the Apps view lists the Claude Code entry
- **THEN** it shows the Claude Code icon (`claude.png`), the name `Claude Code`, move controls and the enable switch, and no edit or delete control

#### Scenario: Claude Code entry shows live activity
- **WHEN** a Claude Code session is active
- **THEN** the entry's preview line shows the live Claude Code presence lines (for example `Claude Code · Editing main.rs in my-project`) and updates as hook events arrive
- **AND** with no active session it shows `Claude Code · Waiting for a session`

#### Scenario: Drag a card to a new position
- **WHEN** the user presses on the row of the fourth app, moves the pointer up past the second app and releases
- **THEN** the app becomes second, the apps in between move down one place, and the new order is saved

#### Scenario: Click still opens the editor
- **WHEN** the user clicks an app's row without moving the pointer
- **THEN** the editor opens or closes and the order does not change

#### Scenario: Editor never starts a drag
- **WHEN** the editor of an app is open and the user presses in one of its fields, its buttons or its text and moves the pointer
- **THEN** no drag starts, and text can be selected as usual

#### Scenario: Cancel a drag
- **WHEN** the user presses Escape while dragging a card
- **THEN** the card returns to its place and the order does not change

#### Scenario: Keyboard move
- **WHEN** an app's row has focus and the user presses Alt+Down
- **THEN** the app moves down one place, focus stays on its row, and the new position is announced to assistive technology

#### Scenario: Reorder in Dynamic mode
- **WHEN** Dynamic is selected and the user drags an app to a new position
- **THEN** the new order is saved, and Discord still shows the app in focus

### Requirement: App editing
Editing an app SHALL offer the fields Name, First line and Second line. Below the lines, two "Insert" buttons SHALL add `{title}` or `{file}` at the cursor of the line last edited (First line when neither was edited), and each button SHALL explain its placeholder in a tooltip on hover and keyboard focus; the `{title}` tooltip says when the title is left out. Image, Discord application ID and the process the app matches SHALL be under "More options", and the application ID SHALL be marked optional. "More options" SHALL start open when Image or the application ID is in use. Save, Cancel and Delete actions SHALL be available, and all labels SHALL be in English.

#### Scenario: Save an edit
- **WHEN** the user changes the first line and selects Save
- **THEN** the change is saved and the row's preview line shows the new text

#### Scenario: Cancel an edit
- **WHEN** the user changes a field and selects Cancel
- **THEN** the change is discarded and the edit form closes

#### Scenario: Insert a placeholder
- **WHEN** the user types `Reading ` in Second line and selects the `{title}` Insert button
- **THEN** Second line reads `Reading {title}` and the cursor is after the placeholder

#### Scenario: Advanced fields are folded away
- **WHEN** the user opens the editor of an app that uses the automatic image and no application ID
- **THEN** Image, Discord application ID and the matched process are hidden until the user opens "More options"
