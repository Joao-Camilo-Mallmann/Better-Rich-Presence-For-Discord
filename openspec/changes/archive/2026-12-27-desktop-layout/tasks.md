## 1. Layout

- [x] 1.1 Window size, `preventOverflow`, the `wide` breakpoint and `useIsWide`
- [x] 1.2 Now beside Apps and Settings; tabs, roles and reading order for both layouts
- [x] 1.3 Settings in two columns, save bar from edge to edge
- [x] 1.4 "Add app", the app editor and the first-run guide in a wide window

## 2. Look

- [x] 2.1 Tabs as one flat bar
- [x] 2.2 The preview as a Discord profile, and simpler Claude Code chats

## 3. Verification

- [x] 3.1 Browser checks at 360, 420, 839, 840, 1000, 1366 and 1920 px: layout, resizing, keyboard, settings, list
- [x] 3.2 The checks of the earlier changes still pass
- [x] 3.3 The real window on Windows
- [x] 3.4 `bun run test`, `bun run build`, `bun run compiler:check`, `openspec validate desktop-layout --strict`

## 4. Documentation

- [x] 4.1 `docs/DESIGN.md`, and the pictures and texts of the window in the README, guides and landing page
- [x] 4.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (N/A: the layout rules are in `docs/DESIGN.md`)
