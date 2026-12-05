## 1. Drag to reorder

- [x] 1.1 Add `src/hooks/useDragReorder.ts`: pointer-event drag with a 5 px threshold, `[data-no-drag]` and form-field exclusions, item measurement, target index, auto-scroll of the scroll container, Escape to cancel, and click suppression after a drop
- [x] 1.2 Wire the hook into `src/components/AppList.tsx`: item transforms while dragging, lifted style for the dragged card, no transitions on drop, and dragging only while reordering is allowed
- [x] 1.3 Keep an optimistic order in `AppList` until the refetched rules arrive; drop it when saving fails
- [x] 1.4 Make the Claude Code entry's header a plain element instead of a disabled button, and mark the expanded editor `data-no-drag`

## 2. Keyboard reordering

- [x] 2.1 Move the focused card with Alt+Up and Alt+Down on its header row
- [x] 2.2 Restore focus after a keyboard-started move (to the row when the used control became disabled) and announce the new position in a polite live region
- [x] 2.3 Update the position button's tooltip to mention dragging and Alt+Up / Alt+Down

## 3. Simpler editor

- [x] 3.1 Add a compact size to `SegmentedControl`
- [x] 3.2 Replace the placeholder hint with `{title}` / `{file}` Insert buttons that insert at the caret of the last edited line, with tooltips on hover and keyboard focus
- [x] 3.3 Replace the "Window title" select with a "Default / Show / Hide" segmented control with option tooltips, and shorten the locked-app reasons to one line
- [x] 3.4 Move "Matches …" under "More options", shorten the Image hint, mark the application ID optional, and make Delete less prominent

## 4. Verification

- [x] 4.1 `bun run compiler:check` passes
- [x] 4.2 `bun run build` passes
- [ ] 4.3 In the running app: drag reorders in Dynamic and Priority list modes, clicks open and close cards, the switch and move buttons work, the open editor never starts a drag, Escape cancels, Alt+Up / Alt+Down move and keep focus, Insert buttons and the window-title control save correctly
  - Checked so far only in the frontend with a mocked Tauri backend (browser harness): every behavior above except the enable switch passed. Still to do in the Tauri window.

## 5. Documentation

- [x] 5.1 Update `docs/DESIGN.md` (App Window Layout) to list the window-title control as a segmented-control use
- [x] 5.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise): N/A, no convention or workflow changed
