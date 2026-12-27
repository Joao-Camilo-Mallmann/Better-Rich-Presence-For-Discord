# Design

## Context

`running_programs` in `infrastructure/processes.rs` feeds both picker commands. On Windows it hides 20 names and lists everything else. On Linux it lists the current user's processes except known desktop daemons. `installed_apps` finds installed apps separately, and `merge` joins the two.

Measured on one Windows 11 computer: 135 different program names were running. 130 of them had neither a catalog entry nor a window of their own outside the Windows folder.

## Goals / Non-Goals

**Goals:**
- No services, driver helpers or update agents among the running programs.
- No list of names to maintain on Windows.
- An app the user can see on the screen is always offered.

**Non-Goals:**
- Marking an app outside the catalog as running while it is only in the tray.
- Cleaning up the installed list, or changing the picker's screen.
- Changing which app is detected as focused. `activity/` is not touched.

## Decisions

### 1. Windows: a program has to qualify

Listed when the catalog knows the executable, or when it has an app window. This replaces the names to hide.

A program without a rule is still shown on Discord while it has focus, and the picker is the only way to add the rule that hides it. So everything a user can bring to the front has to be offered, also Explorer and Remote Desktop. Windows itself keeps windows ready that nobody sees (the text input host, a suspended Settings). They count as visible but are cloaked, so a program in the Windows folder needs a window that is not cloaked. `ApplicationFrameHost.exe` is the one name left: it frames the windows of Store apps and is no app.

Alternatives:
- *A longer list of names:* every vendor adds its own services, so the list is always behind.
- *Asking the service manager, or leaving out session 0:* many helpers are neither services nor in session 0. They run as normal programs of the user.
- *Hiding everything under the Windows folder:* Explorer and Remote Desktop could no longer be hidden from Discord, and most helpers are under Program Files anyway.
- *Asking for a window that is not cloaked from every program:* apps on another virtual desktop and minimized Store apps are cloaked too.

The Windows folder check matches the one for installed shortcuts in `installed_apps/shortcut.rs`. It looks at the first folder of the path, so `Program Files\WindowsApps`, where Store apps are, does not match.

### 2. What an app window is

Visible, with a title, without an owner window, and without the tool window style. Overlays and message-only helpers fail at least one of these. `GetWindowTextLengthW` answers whether there is a title without reading it, because titles are personal data.

While a Store app is on screen, its own window is a child (`Windows.UI.Core.CoreWindow`) of a window that `ApplicationFrameHost.exe` owns. Both owners are collected; the host is then left out by name. Store apps are not in the installed list, so the running list is the only place they can appear. No unit test can cover this; it is checked with a real Store app.

### 3. Linux: only what is certainly background is dropped

Some apps can only be offered while they run: Flatpaks and script wrappers outside the catalog, whose process name the installed entry does not tell. Some desktops also give no list of windows. A rule like the one on Windows would hide real apps there.

systemd's guidance for desktops puts the parts of the session in `session.slice`, background work in `background.slice` and apps in `app.slice`. Services in the first two are dropped. Two kinds of programs in them can be apps and stay:

- **Scopes.** VTE, the library behind many terminals, puts what it starts into a `vte-spawn-*.scope` in the terminal's own slice.
- **Services that start apps.** An app can stay in the unit that started it: GNOME Shell, Plasma, KWin, window managers started by uwsm (which documents this), the message bus, the desktop portal and Dolphin. Their own processes are mostly hidden by name already; the rest stay listed, as today.

Unit names are not used to recognize apps: snaps, D-Bus activated apps and terminals do not all follow the `app-` naming.

### 4. Pure rules, thin adapters

Both rules are functions of plain values and are compiled for tests on every system, so the Linux rule is also tested on Windows. Reading windows and `/proc` stays around them.

## Risks / Trade-offs

- [A portable app outside the catalog without a window disappears] → It is listed again as soon as its window is open, and adding it to the catalog fixes it for good.
- [An installed app outside the catalog that is only in the tray is not marked as running] → It is still offered through the installed list. Knowing better would need the installed list inside `running_programs`.
- [A helper opens a real window] → It is offered. It is indistinguishable from an app, and the user can see it.
- [Desktops that do not use the slices keep some daemons] → Same as today. The known names are still hidden.
