## ADDED Requirements

### Requirement: Installed apps are found without starting them
The system SHALL list installed desktop apps from the shell's AppsFolder on Windows and from visible `.desktop` entries on Linux, without administrator rights. It SHALL leave out uninstallers, installers, script hosts and entries hidden from menus.

#### Scenario: App that is not running
- **WHEN** an app with a normal shortcut or `.desktop` entry is installed and not running
- **THEN** it is listed with `installed: true` and `running: false`

#### Scenario: Hidden Linux entry
- **WHEN** a `.desktop` entry has `NoDisplay=true` or `Hidden=true`
- **THEN** it is not listed as installed

### Requirement: Only reliable executable names are offered
An app that is not running SHALL be listed only when the name its process will have can be read from the installed entry.

#### Scenario: Flatpak app
- **WHEN** an entry runs `flatpak run --command=foo org.example.Foo` and the catalog lists `foo`
- **THEN** the app is listed with the process name `foo`

#### Scenario: Flatpak app outside the catalog
- **WHEN** an entry runs `flatpak run --command=bar org.example.Bar` and the catalog does not list `bar`
- **THEN** the app is not listed until it is running

#### Scenario: Updater shortcut
- **WHEN** a Windows shortcut starts `Update.exe --processStart Foo.exe`
- **THEN** the app is listed with the process name `foo.exe`

#### Scenario: Script wrapper
- **WHEN** an entry starts a shell script that the catalog does not list
- **THEN** the app is not listed until it is running

#### Scenario: Script the catalog knows
- **WHEN** an entry starts `google-chrome-stable`, a script that belongs to the catalog entry `chrome`
- **THEN** the app is listed as Google Chrome, and its rule applies to the process `chrome`

### Requirement: Installed and running apps form one list
The system SHALL merge apps with the same normalized executable name or the same catalog entry into one item that says whether the app is installed and whether it is running. It SHALL use the catalog name only when the executable belongs to that entry.

#### Scenario: Installed and running
- **WHEN** Firefox is installed and running
- **THEN** the list has one Firefox item with `installed: true` and `running: true`

#### Scenario: Browser fork
- **WHEN** Google Chrome and Helium are installed and both run as `chrome.exe`
- **THEN** the list has one item for each, and a rule added for Helium applies to Helium and not to Chrome

#### Scenario: Unknown app
- **WHEN** an installed app is not in the catalog
- **THEN** it is listed under its installed name, with the generic icon

### Requirement: Discovery keeps local data private
Executable paths, launch arguments and platform ids SHALL NOT be sent to the frontend, written to the log or saved. The log SHALL contain only counts.

#### Scenario: App in the user's profile folder
- **WHEN** an app's target path contains the user name
- **THEN** neither the command result nor the log contains the path

### Requirement: Discovery failure keeps the picker usable
When installed apps cannot be listed, the system SHALL still return the running apps and say that installed apps are missing.

#### Scenario: Source fails
- **WHEN** the installed-app source returns an error or takes longer than 10 seconds
- **THEN** the running apps stay listed and the picker shows a short notice

#### Scenario: Picker reopened during a slow search
- **WHEN** the picker is closed and opened again while a search for installed apps is still running
- **THEN** no second search is started
