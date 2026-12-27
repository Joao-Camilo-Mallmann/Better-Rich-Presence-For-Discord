## ADDED Requirements

### Requirement: Unreadable files are not overwritten
The system SHALL NOT replace `settings.json` or `rules.json` when the file exists but could not be loaded at startup, unless a copy with the same content was kept next to it first. This includes the write when the app closes. A copy SHALL NOT replace an earlier copy.

#### Scenario: Damaged file
- **WHEN** the app starts and `settings.json` or `rules.json` is empty, cut off or not valid JSON
- **THEN** its content is kept as `settings.unreadable-<number>.json` or `rules.unreadable-<number>.json` in the same folder
- **AND** the app starts with the defaults for that file and can save changes

#### Scenario: Damaged a second time
- **WHEN** a file is damaged and a copy from an earlier start exists
- **THEN** the new copy gets the next free number and the earlier copy is unchanged

#### Scenario: Locked file
- **WHEN** another program keeps the file from being read for longer than the app tries
- **THEN** the app starts with the defaults for that file
- **AND** nothing is written to the file until the next start, also not after the other program has released it and not when the app closes
- **AND** a change the user makes to that file's content is refused with a message

#### Scenario: Locked settings and sharing
- **WHEN** `settings.json` could not be read and is left as it is
- **THEN** sharing is off until the next start, and the notice says so

#### Scenario: Other file is fine
- **WHEN** only one of the two files could not be read
- **THEN** the other one is loaded and saved as usual

### Requirement: Short locks are waited out
The system SHALL try again for about two seconds before it treats a file as unreadable.

#### Scenario: Scanned by an antivirus
- **WHEN** a file is locked at startup and released within a second
- **THEN** its content is loaded and the user sees no notice

### Requirement: Notice about an unreadable file
The window SHALL tell the user in plain words which of the two, settings or app list, could not be read. It SHALL say where the old file was kept or, when it was left in place, how to get it back. The notice SHALL stay until the user closes it or the app ends. Log messages about it SHALL contain file names only, without folders or file content.

#### Scenario: Kept under another name
- **WHEN** a damaged file was kept
- **THEN** the notice names the settings or the app list and shows where the old file is

#### Scenario: Left in place
- **WHEN** a file was left as it is
- **THEN** the notice says that changes cannot be saved now, and to quit from the tray menu and open the app again

#### Scenario: Not a new user
- **WHEN** `settings.json` or `rules.json` exists but could not be read
- **THEN** the first-run guide is not shown, neither now nor at the next start

### Requirement: New and normal starts are unchanged
The system SHALL show no notice and create no copy when a file does not exist or was loaded.

#### Scenario: New installation
- **WHEN** neither file exists
- **THEN** the app saves the defaults and shows the first-run guide

#### Scenario: Normal start
- **WHEN** both files can be read
- **THEN** their content is used and kept
