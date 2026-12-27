## Context

A catalog entry decides the name, icon, activity text and title privacy of an app. An app that is not in the catalog falls back to its file name, no icon and the activity "Active".

## Decisions

- **Executable names come from package sources** (Scoop, Flathub, Arch, vendor documentation), not from memory. Generic names such as `launcher.exe` or `chat.exe` are left out, because another program could match.
- **Launchers are `gaming`, not `communication`.** "Chatting / In a call" is wrong for Steam. `gaming` existed in the code without an app in it.
- **`gaming` joins the never-title categories.** The window of a Steam chat is titled with the friend's name.
- **Torrent clients are `generic`** ("Active"). They are not remote-access tools, and `generic` puts no title in a generated presence.
- **calibre has no icon.** Its logo is GPL-3.0, which `docs/Icons.md` does not cover.

## Risks / Trade-offs

- An executable name confirmed by a single source can be wrong on some systems. The app then shows as it does today, without an icon.
