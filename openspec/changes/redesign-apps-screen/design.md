## Context

Three proposals (Antigravity, Fable, Opus) were merged into one prototype made of the real components, and the same three reviewed its screenshots. The maintainer approved the result.

On a normal Windows computer "Add app" went from 153 entries to 41 with the filter for background programs. Of those 41, 19 were installed programs that are not in the catalog and were not open: settings programs, command prompts, driver tools.

## Goals / Non-Goals

**Goals:** someone who never read the documentation can hide an app, put one first, and find an app to add. The look stays the one in `docs/DESIGN.md`.

**Non-Goals:** new features, other views, a change of how the shown app is chosen.

## Decisions

### Names in the interface, not in the code
`priority_mode_enabled`, the commands and the other specs keep "Dynamic" and "Priority list". Renaming a saved setting would need a migration and change nothing for the user.

### Groups by what the user knows
An app is in exactly one group, in this order: already in the list, a game, open, known to the catalog, other. An unknown program that is open is in "Open now", because the user is looking at it. "Known" is decided in the frontend with the catalog it already has, so the payload stays the same.

*Alternative:* leaving unknown installed programs out. A real app that is not in the catalog could then only be added while it runs, without a hint why.

### Empty text means automatic
A rule whose first line is empty or the app's name, and whose second line is empty or "Working", has the default text. It now always shows the generated activity and not only when title sharing is on. New rules are saved with empty lines.

- A placeholder such as `{activity}` would show as plain text in older versions that read the same file.
- With an empty first line, renaming the app does not turn the rule into one with custom text.
- An empty second line under a first line of the user's own stays empty.

The generated activity follows the title rules, so nothing new is published.

### A native dialog
`<dialog>` with `showModal()` keeps the keyboard inside, closes with Escape and gives focus back. The previous picker did this by hand, and only partly.

## Risks / Trade-offs

- **A real app outside the catalog starts folded** → the search finds it, opening it moves it to "Open now", and adding it to the catalog fixes it for everyone.
- **Someone who emptied the second line to show only the name now sees the activity** → a first line of their own keeps the second one empty. The text holds no title unless they share titles.
- **People who know the old names** → the sentence under the choice says what each mode does.
