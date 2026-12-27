## Why

Many well-known computer apps are not in the catalog. Spotify, Steam, WhatsApp and Telegram show on Discord without an icon and with a name guessed from their file. For most of them the logo is already in the repository or on theSVG.

## What Changes

- 70 apps are added to `apps.json`, the most famous first. Each has its logo from theSVG, except calibre, whose logo has a GPL-3.0 license. Games are not added: Discord shows them itself.
- Premiere Pro and Audition also match the executable names Adobe uses today.
- Game stores and launchers use the category `gaming`. No app used it until now.
- The activity of `gaming` is "Browsing games" instead of "Playing", because a store is not a game being played.
- `gaming` never publishes window titles: the chat windows of a launcher carry other people's names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `presence-display`: the text and the title rule of the `gaming` category.

## Impact

- **Data:** `apps.json`, `scripts/icon-sources.json`, `public/assets/icons/`.
- **Backend:** `domain/activity_text.rs`, `domain/title_privacy.rs`.
- **Docs:** app and icon counts in the README, guides, landing page and `llms.txt`; the categories in `CONTRIBUTING.md`.
- **Privacy:** stricter. No dependency, network request or permission is added.
