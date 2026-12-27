# app-discovery Specification

## Purpose
Defines how "Add app" finds the apps it offers: installed and running programs in one list, only with a process name that is certain, without background programs, and without private data in the log or on the way to the window.
## Requirements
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

### Requirement: Running programs on Windows are apps
On Windows the system SHALL list a running program only when the catalog knows its executable, or when the program has an app window. An app window is visible, has a title, belongs to no other window and is not a tool window. For an executable in the Windows folder the window SHALL also be open: on the screen or minimized, and not one that Windows keeps from the screen. The program that only frames the windows of Store apps SHALL NOT be listed. A window that Windows shows on behalf of a Store app counts as the Store app's. The system SHALL NOT read window titles for this.

#### Scenario: Service
- **WHEN** a program without a window runs and the catalog does not know it
- **THEN** it is not listed as running

#### Scenario: App in the tray that the catalog knows
- **WHEN** a catalog app runs without a window
- **THEN** it is listed as running

#### Scenario: App outside the catalog
- **WHEN** a program outside the catalog and outside the Windows folder has an app window
- **THEN** it is listed as running

#### Scenario: Store app
- **WHEN** a Store app outside the catalog is open, on screen or minimized
- **THEN** it is listed as running, and the Windows program that shows its window is not

#### Scenario: Program of Windows that is open
- **WHEN** a folder window or Remote Desktop is open
- **THEN** the program is listed as running, so a rule can hide or change what Discord shows for it

#### Scenario: Window that Windows keeps ready
- **WHEN** a program in the Windows folder outside the catalog has only windows that Windows keeps from the screen
- **THEN** it is not listed

#### Scenario: Several processes
- **WHEN** a program has several processes and only one of them has an app window
- **THEN** the program is listed

### Requirement: Background programs on Linux are left out
On Linux the system SHALL leave out a running program that systemd runs as a service in the user's `session.slice` or `background.slice`, unless the catalog knows it. It SHALL NOT leave out programs in a scope, nor in a service that starts apps: the desktop's shell, its window manager, the message bus and the desktop portal. A program whose place cannot be read, or is any other, SHALL be treated as before.

#### Scenario: Part of the desktop session
- **WHEN** a program outside the catalog runs in `session.slice/example.service`
- **THEN** it is not listed as running

#### Scenario: App started by the window manager
- **WHEN** a program outside the catalog runs in the unit of the window manager, `session.slice/wayland-wm@example.service`
- **THEN** it is listed unless its name is a known desktop daemon

#### Scenario: App started from a terminal
- **WHEN** a terminal runs in `session.slice` and starts a program outside the catalog, which gets the scope `session.slice/vte-spawn-1b2c.scope`
- **THEN** the program is listed unless its name is a known desktop daemon

#### Scenario: Flatpak app that is only known while it runs
- **WHEN** a Flatpak app outside the catalog runs in `app.slice`
- **THEN** it is listed as running

#### Scenario: Desktop without systemd slices
- **WHEN** a program runs in a login session scope, or its cgroup cannot be read
- **THEN** it is listed unless its name is a known desktop daemon

