## Why

People who are not technical do not understand the Apps view. "Dynamic" and "Priority list" say nothing to them, nothing tells them that apps already show without being in the list, and "Add app" lists executable names and helper programs next to the apps they look for. An app they add shows the word "Working", which is wrong for a music player.

## What Changes

- The modes are called **App I'm using** and **My list first**, each with one sentence that is always visible instead of a tooltip.
- The view says what the list is for: to show an app before others, to hide it, or to change its text. A new user reads "Nothing to set up".
- Positions, arrows and dragging are offered only where order has an effect.
- An app that is switched off reads "Hidden from Discord".
- **Add app** has groups instead of filters: Open now, On this computer, Already in your list, Games. Installed programs the catalog does not know are folded under "Other programs". The search always looks everywhere.
- After an app is added, its card opens with a note about what can be done next. Picking an app that is already in the list opens its card.
- An app without text of its own shows what it is for ("Playing media", "Browsing the web"), as apps outside the list already do.
- Hiding an app while its editor is open is no longer undone by Save.
- An editor that was renamed in the list shows the new name on Discord.
- A change that cannot be saved is reported and dropped, instead of looking saved until the next start.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `main-window`: the Apps view, the mode names, the app editor and the picker.
- `presence-display`: the text of a rule that still has the default text, and the name of a renamed editor.

`main-window` also changes in `add-app-discovery`, which must be archived first: this change replaces its picker filters.

## Impact

- **Frontend:** `src/pages/Apps.tsx`, `src/components/{AppPicker,AppList,AppRuleCard,AppIcon}.tsx`, `src/apps/discovery.ts`; mode names in `Dashboard.tsx` and `Settings.tsx`.
- **Backend:** `domain/window_presence.rs` and `application/state.rs`. No command, payload or setting changes.
- **Saved data:** new rules have empty text lines. Rules with the old "Working" text stay as they are and also get the automatic text.
- **Docs:** `docs/DESIGN.md`, `docs/Games.md`, README, guides, landing page, `llms.txt`, and the pictures of the Apps view.
- **Dependencies, network, permissions:** none added.
