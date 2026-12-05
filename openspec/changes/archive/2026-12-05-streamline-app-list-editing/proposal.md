## Why

The expanded app editor in the Apps view shows four controls, two help paragraphs and a process line at once, so the fields a user came to change are hard to find. Reordering apps works only through small move buttons or by typing a position, although dragging a card is what people try first.

## What Changes

- The app editor shows Name, First line and Second line first. The `{title}` and `{file}` hint becomes two "Insert" buttons that add the placeholder to the line being edited; when `{title}` is left out moves into the button's tooltip.
- The per-app "Window title" choice becomes a segmented control with the options "Default", "Show" and "Hide"; the explanation moves into the option tooltips. An app that cannot show its title gets one short line instead.
- "Matches the process …" moves under "More options", next to Image and Discord application ID. Help text is shortened everywhere in the editor.
- An app card can be dragged to a new position from anywhere on its header row. A click still opens or closes the editor. The expanded editor, its fields and any text input never start a drag.
- Alt+Up and Alt+Down move the focused card. The move buttons and the position field stay. After a keyboard move, focus stays on the control that was used and the new position is announced.
- Reordering works the same in Dynamic and Priority list modes, and stays disabled while the list is filtered.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `main-window`: the "Apps view" requirement gains dragging and keyboard reordering; the "App editing" requirement describes the shorter editor, the Insert buttons and the process name under "More options".

## Impact

- Frontend only: `src/components/AppRuleCard.tsx`, `src/components/AppList.tsx`, a new `src/hooks/useDragReorder.ts`, and `src/components/SegmentedControl.tsx` (compact size).
- No change to Tauri commands, payloads or the stored rule format.
- The in-progress change `harden-presence-title-privacy` names the first window-title option "Follow Settings" in its `main-window` delta. This change renames that option "Default" with the same meaning; that delta's wording needs a matching update before it is archived.
