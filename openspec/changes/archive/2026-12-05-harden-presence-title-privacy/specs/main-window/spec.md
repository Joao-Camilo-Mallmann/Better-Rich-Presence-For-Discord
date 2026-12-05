## ADDED Requirements

### Requirement: Privacy group in the Settings view
The Settings view SHALL include a Privacy group with one switch, "Show window titles on Discord", bound to `share_window_titles`. The switch SHALL be off until the user turns it on. Its help text SHALL say that page, document and media titles become visible to everyone who can see the user's Discord status, and that browsers which cannot signal a private window never show page titles. The switch SHALL be saved with "Save changes" like the other settings.

#### Scenario: First time the group is shown
- **WHEN** the user opens Settings on a fresh install or after updating from a version without the setting
- **THEN** the "Show window titles on Discord" switch is off

#### Scenario: Turning the switch on
- **WHEN** the user turns the switch on and selects "Save changes"
- **THEN** `share_window_titles` is saved as `true` and the Status Preview shows the title text that Discord now receives

#### Scenario: Turning the switch off again
- **WHEN** the user turns the switch off and selects "Save changes"
- **THEN** the next presence contains no window-title text

### Requirement: Window-title choice on the app card
The editor of an app card in the Apps view SHALL offer a "Window title" choice with three options, "Default" (follow Settings), "Show" and "Hide", saved as the rule's `share_window_title` (not set, `true`, `false`) with the card's Save button. The choice SHALL be offered only for catalog apps in the categories `browser`, `productivity`, `design`, `developer` and `media`, and among browsers only for `firefox`, `librewolf`, `zen` and `edge`. For any other app the card SHALL say that the app does not show its window title instead of offering the choice.

#### Scenario: App that can show its title
- **WHEN** the user opens the editor of the Firefox card
- **THEN** the "Window title" choice is shown and reads "Default" for a rule that never set it

#### Scenario: Choosing to show the title for one app
- **WHEN** the user picks "Show" on the Firefox card and saves
- **THEN** the rule is saved with `share_window_title: true`

#### Scenario: Locked app
- **WHEN** the user opens the editor of the Windows Terminal, Outlook or Google Chrome card
- **THEN** no choice is offered and the card says the app does not show its window title
