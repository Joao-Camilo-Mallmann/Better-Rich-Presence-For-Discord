# Changelog

## 1.2.0

More room, an easier way to choose your apps, and games left to Discord. Everything that changed since [v1.1.1](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/releases/tag/v1.1.1).

### New

- **Desktop layout.** The window opens at 1000×720 instead of 420×720. What friends see stays on the left while you change Apps or Settings on the right. A small window still works, with three tabs.
- **Discord shows your games.** While you play a game Discord recognizes, Better Rich Presence sends nothing, so friends see the game itself. Your status comes back when you close it. You can turn this off with **Let Discord show my games** in Settings.
- **Add apps that are not running.** "Add app" listed only running programs. It now also finds the apps installed on Windows and Linux, puts the ones you have open first, and leaves out background programs. Programs the app does not know are folded at the end.
- **Live preview for every app.** The card of an app shows what friends will see while you edit it. Choose **Automatic** text or write **My own**.
- **70 more apps.** Spotify, Steam, WhatsApp, Telegram, Signal, Deezer, Godot, Ollama and others, 69 of them with their logo. The catalog now has 364 entries.
- **First-run guide.** Three short steps show what friends see, whether Discord is connected, and what is shared. Open it again in Settings → Help.

### Improved

- **Clearer Apps screen.** The two modes are now called **App I'm using** (before: Dynamic) and **My list first** (before: Priority list), each explained in one sentence.
- **Better automatic text.** An app without text of its own says what it is for, such as "Playing media" or "Browsing the web", instead of "Working". With titles turned on, Spotify shows the artist and the song.
- **Cleaner tray menu.** Actions on top, then your state and the lines friends see, then Quit.
- **Your text is safe.** Text you typed for an app stays when its card closes or you search the list. A change that cannot be saved is reported instead of looking saved.
- **Steadier controls.** Buttons no longer move under the pointer, and number fields have their own up and down buttons that respect the limits.
- **Better keyboard use.** Focus stays in the list after you move or remove an app, is visible in number fields, and is no longer covered by the Save bar.

### Fixed

- **Wrong app names.** Chrome could show up as "Looker Studio (web)" and Excel as "Excel (Data Analysis)". Every program now belongs to one app, and entries saved with a wrong name are repaired if you had not changed their text.
- **Edge settings had no effect.** An entry for Edge in your list never matched the browser. One entry now covers every program of an app, such as both versions of Teams.
- **Wrong status after Discord restarts.** If Discord restarted while a hidden app was in front, your status said "Browsing the PC" instead of nothing.
- **Wrong status after a break.** Coming back from "Away" could show a hidden app as "Browsing the PC" or bring back an app you had already left.
- **Turning Share on could reveal a hidden app.** It sent a general status while the current app was hidden.
- **Share could stay on by mistake.** If the setting could not be saved, turning Share off could leave your last status on Discord. The window now says that sharing is still on.
- **Double clicks hit the wrong app.** Double-clicking a button in the list could switch off the app that moved under the pointer.
- **Missing fonts.** The app's own security rules blocked its fonts, so the installed app used a system font. The fonts now ship with it.
- **Crash on some program names.** A short name with letters outside the English alphabet could crash the app.
- **A status could get stuck.** When Discord refused a status, for example an "Away" message of a single symbol such as ☕, the app stopped updating until you restarted it. An app you hid afterwards stayed visible to friends.
- **Private names from code editors.** Some editors put the computer's name or a folder path in their title, and friends could see it. It is now left out.
- **Microsoft Store apps.** On Windows they all showed under the name of one Windows program, and switching one off did nothing.
- **"What friends see" is true.** It no longer shows "Browsing the PC" while a hidden app is in front, or a made-up profile while Discord is closed.
- **Busy after sleep.** After the computer slept, the app could check the open window thousands of times at once.

### Project

- **Simpler backend.** The Rust code is split into clear layers, and the part that decides what Discord shows was rewritten with tests for every rule. `cargo test` now runs 420 checks.
- **How it works.** Two diagrams explain the path from the focused window to Discord and the parts of the code ([HowItWorks.md](docs/HowItWorks.md)). [Games.md](docs/Games.md) explains how games are recognized.
- **Your own Application ID in development builds.** Contributors can enter their Discord Application ID in Settings. Released builds always use the ID they were built with. With an ID of your own, apps show under their own name.
- **Corrected documents.** The README, guides and website had wrong statements about privacy, download size and setup. They also have new pictures with sample data.
- **Safer builds.** The Linux build stops when the Discord ID is missing, formatting is checked on its own, and `Cargo.lock` has the current security updates.
- **Website.** The site is published only with a release.

### Upgrading from 1.1.1

1.2.0 arrives through the in-app update. Your apps, their order, your texts and your settings are kept.

- An app whose second line was empty or "Working", and whose first line you never changed, now uses the automatic text.
- Games that Discord recognizes are no longer shown by Better Rich Presence, also when they are in your list. Turn off **Let Discord show my games** to get the old behavior back.

### Contributors

- [@Joao-Camilo-Mallmann](https://github.com/Joao-Camilo-Mallmann)
- [@SoufianoDev](https://github.com/SoufianoDev)

## 1.1.1

This release fixes security and privacy issues. Everything that changed since [v1.1.0](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/releases/tag/v1.1.0).

### New

- **Drag apps to reorder them.** Drag an app card by its header row in the Apps tab, or move the focused card with Alt+Up and Alt+Down. The move buttons and the position field still work.
- **Window title choice per app.** Each app card has a **Window title** choice (Default, Show, Hide) that overrides the Settings switch for that app.

### Improved

- **Shorter app editor.** Name, First line and Second line come first, two **Insert** buttons add `{title}` or `{file}`, and the matched process moved under More options.
- **Window titles are off by default.** Discord now shows the app and a generic activity (`Browsing the web`, `Working`) instead of the page, document, or media title. You can turn titles on in Settings → Privacy, or for one app with the **Window title** choice on its card in the Apps tab. Editor presences (file, workspace, language icon) are unchanged.
- **Some apps never show their title.** Terminals, SSH, SFTP and remote-desktop tools, mail clients, chat apps, and security apps never show the window title, even with titles turned on or `{title}` in a rule.
- **Titles with personal data are left out.** A title with an email address, a link, a file path, or an IP address is not shown.
- **Private windows stay private.** Private windows of Firefox, LibreWolf, Zen, and Edge show no presence, and the check no longer depends on English words in the title. Chrome, Chromium, Brave, Vivaldi, Opera, Opera GX, Helium, Arc, and Safari give a private window the same title as a normal one, so their page titles are never shown. Tor Browser and apps in the security category show no presence.
- **No raw window titles for sensitive apps.** Database apps, data apps, and apps that are not in the catalog show a generic label instead of the window title.
- **Your Claude Code prompts stay on your computer.** Discord only gets the chat's own title, never a title taken from your prompt. Chat titles stay on by default and can be turned off in Settings → Claude Code.

### Fixed

- **Claude Code hook receiver locked down.** Any local process or web page could send fake events to the hook listener. It now requires a random token created for your install, JSON requests, and a loopback `Host`. It rejects browser requests, limits request size, connections, and tracked sessions, and only runs while hooks are connected.
- **Claude settings file kept safe.** Connecting hooks could replace a symlinked `~/.claude/settings.json` or loosen its permissions. Symlinks and `0600` permissions are now kept.
- **Claude Code metadata reads limited to the right files.** A transcript path or git worktree pointer could point the app at files outside the Claude config directory.
- **Turning an app off now hides it.** A disabled rule fell back to the default presence instead of showing nothing.
- **Linux detection hardened.** Helper programs are resolved from root-owned system directories instead of `PATH`, and the process scan only looks at your own processes.
- **Terminal escape sequences stripped from logs.** Window titles and other untrusted text could inject control characters into the log output.
- **Stricter app sandbox.** The production content security policy no longer allows inline scripts, an unused storage permission was removed, external icons must use HTTPS, and bundled icons load first.

### Project

- **Website security headers.** The landing page and guides are served with frame, content-type, referrer, permissions, and content security policy headers.
- **Release tooling.** A documented release procedure, a banner renderer, and a release-notes script.
- **Integrity tests.** `cargo test` now fails when the version differs between files or a catalog or language icon is missing from the repository. Tests are grouped by feature.
- **Local `.env` for development.** A build reads `DISCORD_CLIENT_ID` from a git-ignored `.env` when the variable is not set, and development builds load icons from `main`.
- Removed outdated copies of the OpenSpec skills for other agents.

### Upgrading from 1.1.0

1.1.1 arrives through the in-app update. If Claude Code is connected, Settings → Claude Code shows **Hooks need update**: click **Reconnect** to install the authenticated hook. Until then, the Claude Code presence does not update.

Page, document, and media titles are no longer shown after the update. To show them again, turn on **Show window titles on Discord** in Settings → Privacy. Rules that use `{title}` keep working, except for private browser windows, the apps that never show their title, and titles with personal data.

### Contributors

- [@Joao-Camilo-Mallmann](https://github.com/Joao-Camilo-Mallmann)

## 1.1.0

Everything that changed since [v1.0.0](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/releases/tag/v1.0.0).

### New

- **Linux support.** Focused-window, running-app, and idle detection on X11, GNOME Wayland, Hyprland, and Sway, with a process-scan fallback. Ships as `.deb`, `.rpm`, and `.AppImage`, with a tray menu and login autostart. Settings shows the detection backends in use and a setup hint when detection is degraded.
- **Claude Code integration.** One-click connect in Settings installs local HTTP hooks (loopback only). The presence shows the chat title, model, and git branch, supports several chats with session pinning, and expires on its own when a session ends.
- **In-app updates.** The app checks GitHub for a newer signed release 15 seconds after startup and every 24 hours, then offers **Update now** in a banner, the tray menu, and Settings. Automatic checks can be turned off.
- **Presence mode selector.** Choose between Dynamic (follow the focused app) and Priority list in the Apps view. Claude Code is an entry in the priority list.
- **Programming language badges.** Editor presences show the workspace and a language icon for the open file.
- **Browser detection.** Browsers that share an executable with their upstream (Helium, Opera GX, Tor Browser, LibreWolf, Chromium) are told apart by window title and executable path. Safari and more executable aliases were added.
- **System tray.** A tray icon with status and quick actions, and start minimized with `--minimized`.

### Improved

- **Discord shows what the preview shows.** The app name goes in the details line, member lists read "Playing <app>", and large images always resolve to a catalog icon instead of a blank.
- **Full-color icons.** Every catalog icon was regenerated from theSVG with variants that stay readable on dark backgrounds. The catalog grew from 286 to 294 apps.
- **Reorganized main window.** New status band, toggles, and a cleaner Apps, Dashboard, and Settings layout.
- **Faster UI.** React 19.3 with the React Compiler on Vite 8; renders over the same scripted interactions dropped from 107 to 41.
- **Readable logs.** Structured, colored backend logs filtered by environment variables.

### Fixed

- Idle thresholds above one minute never triggered, on every OS.
- Retry threads leaked while Discord was closed; exactly one client is kept alive now, and the Discord user is reported again after a reconnect.
- Opening the app's own window cleared the Discord presence.
- Window titles that only repeat the process name were shown as the activity.
- Windows autostart could register a development build and open a blank window at sign-in.
- The segmented control became unreachable by keyboard when no option matched.

### Project

- Released under the MIT License, with a contributor guide.
- New landing page built around real app screenshots, plus seven guides under `/guides/`.
- The Iconify dependency was removed; `icon_url` in `apps.json` is the single icon source.
- Release workflow that builds signed Windows and Linux packages into a draft GitHub release.

### Upgrading from 1.0.0

Version 1.0.0 has no update check. Install 1.1.0 by hand once; later versions arrive through the in-app update.

### Contributors

- [@Joao-Camilo-Mallmann](https://github.com/Joao-Camilo-Mallmann)
