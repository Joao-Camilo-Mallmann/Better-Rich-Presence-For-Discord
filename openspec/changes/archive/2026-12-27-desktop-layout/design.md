## Context

Both layouts are the same three views, always mounted. What changes at 840 px is which of them are visible and where they stand.

## Decisions

### 1. Now stands beside the others
People open Apps and Settings to change what friends see, so the preview is the one thing worth keeping in view. A side menu with one wide view was rejected: it fills the space with a menu for three entries, and the preview would still be a click away.

### 2. One place decides what is wide
`useIsWide` decides the tabs, roles and reading order; the `wide:` classes only place things. Both use 840 px, the width at which the right side still has the room of the small window. The order in the document follows what is seen: tabs, Now, others in a small window; Now, tabs, others in a wide one. Only the tab bar or the Now view moves, so an open editor keeps its text and focus. A window that gets wide while Now is selected selects Apps for good: were Apps only shown in its place, a narrower window would hide it again, with an open dialog or unsaved text inside.

### 3. Views keep a maximum width
Text lines and rows stay readable: 860 px on the right, 340 px for the preview. From 1600 px on, the left side is drawn 1.2 times larger, because the preview would look lost there.

### 4. The size is not remembered
The window opens at its default size each time, as before. Remembering it needs a plugin and a saved file; it can follow when someone asks.

## Risks

- The default height of 720 px does not fit on a 1280×720 screen. `preventOverflow` makes the window smaller there.
- A wide layout with two scroll areas needs a mouse over the right one to scroll it. This is how Discord itself works.
