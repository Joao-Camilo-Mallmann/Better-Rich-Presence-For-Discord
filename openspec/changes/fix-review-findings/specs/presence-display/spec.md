## MODIFIED Requirements

### Requirement: Default and idle presence text is English
When a presence is shown and no app has been seen yet, it SHALL read `Browsing the PC` / `Just chilling...`. While nothing is sent to Discord, no presence SHALL be reported to the window or the tray. The idle presence SHALL use `Idle` as its state and image text, and the user's idle message as `details`.

#### Scenario: Idle presence text
- **WHEN** the user goes idle with idle message `Away`
- **THEN** `details` is `Away`, `state` is `Idle` and the large image text is `Idle`

#### Scenario: Hidden app
- **WHEN** a hidden app comes to the front and the activity is cleared
- **THEN** the window and the tray are told that nothing is shown

## ADDED Requirements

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
