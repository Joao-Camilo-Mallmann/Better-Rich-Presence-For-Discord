## ADDED Requirements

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
