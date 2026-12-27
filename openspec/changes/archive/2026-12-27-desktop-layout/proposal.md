## Why

The window opens at 420×720, which is small on a desktop screen, and a bigger window only adds empty space around one narrow column. The maintainer asked for a bigger window that uses its space, and for cleaner tabs and a cleaner Now view.

## What Changes

- The window opens at 1000×720, or smaller when the screen has less room. The minimum stays 360×550.
- **Wide window (840 px and more):** the Now view stays on the left all the time, and Apps or Settings is on the right. The effect of a change is visible while it is made. Now has no tab there.
- **Small window:** three tabs and one view at a time, as before.
- **Settings** use two columns when each has the room of the small window.
- **Tabs** are one flat bar, and the selected tab opens into the view. Before, they were three raised blocks and the selected one sat lower than the others.
- **The preview** is laid out like a Discord profile: banner, picture over its edge, name, activity. Before, it was a dark box in a colored box.
- "Add app" and the app editor use the width of a wide window.
- **The first-run guide** shows what it talks about: the card friends see, the state of the connection, and what is and is not shown. Three steps instead of four, in plain words. Its requirements are in `first-run-onboarding`, which is not archived yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `main-window`: window size, the wide layout, and the width of the views.

## Impact

- **Frontend:** `App.tsx`, `Settings.tsx`, `PresenceCard.tsx`, `ClaudeCodeChats.tsx`, `AppPicker.tsx`, `AppRuleEditor.tsx`, `FirstRunGuide.tsx`, `globals.css`, and the new hook `useIsWide.ts`.
- **Window:** size and `preventOverflow` in `tauri.conf.json`.
- **Pictures and texts** of the window in the README, guides and landing page.
- No backend change, dependency, permission or saved setting.
