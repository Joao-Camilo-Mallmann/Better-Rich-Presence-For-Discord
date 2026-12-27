## Context

The menu is a native one, drawn by Windows or by the Linux desktop. It follows the system's light or dark theme and has no pictures or styles of its own.

## Decisions

### 1. Keep the native menu
A small window drawn by the app could show the whole Discord card, with its picture. It was rejected: it would need its own window, focus handling and placement for each desktop, and Linux trays offer only native menus.

### 2. The state first, then the lines of the card
The rows are the state, the name of the activity when it is not the shared one, and the two text lines. A line that repeats the one above is left out. Each row ends after 48 characters, so a long file name does not make the menu wide.

### 3. Rows are added and removed
An empty grey row would look like a mistake, so the menu holds only the rows that have text. `domain/tray.rs` decides the rows and is tested without a desktop; `interface/tray.rs` only copies them into the menu.

## Risks

- Some Linux trays rebuild the menu when a row is added. The rows change only when the status does.
