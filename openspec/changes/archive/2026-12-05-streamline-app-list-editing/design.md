## Context

The Apps view (`src/pages/Apps.tsx`) renders `AppList`, which renders one `AppRuleCard` per rule and owns reordering (`moveRuleToIndex`, saved through `reorder_app_rules`). Today a card moves only through its up and down buttons or by clicking its position number and typing a new one. There is no drag support, and the main window's `dragDropEnabled: false` only turns off Tauri's file-drop handler.

The expanded editor shows the matched process, Name, both lines, a two-sentence placeholder hint, the "Window title" select with a sentence of help, "More options", and Delete / Cancel / Save. The window-title choice and the longer hint come from the in-progress change `harden-presence-title-privacy`; their meaning must stay.

`docs/DESIGN.md` asks for sentence-case labels and help text, a segmented control for a choice between named options, and one-sentence hints in hard-bordered tooltips on hover and keyboard focus.

## Goals / Non-Goals

**Goals:**

- The editor shows only what most edits need; explanations move into tooltips or under "More options".
- A card can be dragged from anywhere on its row without breaking clicks, the switch, the move buttons, or text editing in the open editor.
- Keyboard users can reorder and keep their focus.

**Non-Goals:**

- Touch dragging. The app is a desktop app; a touch press keeps scrolling the list.
- A drag library. Pointer events cover what the list needs, and the project avoids new dependencies without a stated need.
- Any change to rule data, Tauri commands, or the presence engine.

## Decisions

### Pointer events, not HTML5 drag and drop

A `useDragReorder` hook in `src/hooks/` handles `pointerdown` on each list item and listens on `window` for `pointermove`, `pointerup`, `pointercancel` and `keydown` (Escape). A drag starts only after the pointer moves 5 px, so a click stays a click. Once it starts, the hook captures the pointer, measures every item once, and keeps the dragged item under the pointer with `translateY`; the other items shift by the dragged item's height plus the gap to open the slot. On release the hook calls back with `from` and `to`, and swallows the click that follows so the editor does not toggle.

HTML5 drag and drop was rejected: its drag image cannot follow the neo-brutalist styling, it has no movement threshold, and WebView2 needs the Tauri drop handler off for it (it is, but nothing else would rely on that).

Positions are measured in the scroll container's content coordinates, so the hook can scroll `main` when the pointer is near its top or bottom edge and still compute the target.

### What may start a drag

A `pointerdown` from the primary mouse button or a pen on the list item starts a pending drag, except inside `[data-no-drag]`, `input`, `textarea`, `select` or `[contenteditable]`. The whole expanded editor carries `data-no-drag`. The header row's buttons (open, position, move, switch) may start a drag, since a plain click on them still works. Native image dragging is prevented on the item.

The Claude Code entry's header was a disabled `<button>`; disabled form controls do not reliably receive pointer events, so it becomes a plain element.

### Optimistic order

`AppList` keeps the order a move produced, tied to the `rules` array it was made from, until the refetched rules arrive. This avoids a flash of the old order after a drop, and the drop renders without transitions so items do not animate out of their new slots. If saving fails, the optimistic order is dropped.

### Keyboard

Alt+Up and Alt+Down on a card's header row call the same move as the buttons. After any keyboard-started move, focus returns to the element that had it (React moves the DOM node, which drops focus), or to the row when that element became disabled. A polite live region announces "<name> moved to position N of M."

### Editor copy and layout

| Before | After |
| --- | --- |
| "Matches the process notion.exe" at the top | "Matches notion.exe" under "More options" |
| Hint: "Use {title} for the window title and {file} for the open file. The title is left out for private browser windows, terminals, mail and chat apps, and titles with an email address, link, or file path." | "Insert" with two buttons, `{title}` and `{file}`. Tooltips: "The window title. Left out for private windows, terminals, mail and chat apps, and titles with an email, link, or path." / "The open file." |
| "Window title" select: "Follow Settings", "Show on Discord", "Hide" | Segmented control: "Default", "Show", "Hide". Tooltips: "Use your choice in Settings → Privacy." / "Show this app's window title. Everyone who can see your Discord status can read it." / "Never show this app's window title." |
| "Overrides Settings → Privacy for this app. Everyone who shares a server with you can read it." | Folded into the option tooltips, worded like the Settings → Privacy switch |
| Locked reasons, one or two sentences | One line after the "Window title" label, for example "Never shown for this kind of app." |
| Image hint: '"auto" uses the app's own icon. You can also enter an image URL.' | "Keep auto for the app's icon, or paste an image URL." |
| "Discord application ID (optional)" | "Discord application ID" with an "Optional" marker |
| Red filled Delete button | Delete as a quieter button with red text, so Save is the one loud action |

"Default" replaces "Follow Settings" because three equal-width segments do not fit "Follow Settings" at the 360 px minimum window width; the tooltip keeps the meaning. `SegmentedControl` gains a compact size so the control matches the input height inside the editor.

The `{title}` / `{file}` buttons insert at the caret of the line last focused, using the input's stored selection, then return focus with the caret after the placeholder.

## Risks / Trade-offs

- [Dragging from the switch or a move button could toggle or move it on release] → the click after a drag is swallowed, and nothing happens before the 5 px threshold.
- [Tooltips inside the card are clipped by its `overflow: hidden`] → the tooltips sit below their controls, and the editor always has the action row below them.
- [The first-option rename diverges from the `harden-presence-title-privacy` delta] → listed in the proposal; that delta's wording is updated before it is archived.
- [Hidden explanations are less visible] → every moved explanation stays reachable on hover and keyboard focus, and assistive technology reads it through `aria-describedby`.
