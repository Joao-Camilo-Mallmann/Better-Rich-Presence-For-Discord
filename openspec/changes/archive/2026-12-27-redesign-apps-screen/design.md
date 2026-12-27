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

### The preview comes from the backend
What Discord shows depends on the app's kind, on whether its window may be private, on the name of the Discord application and on what the user typed. A copy of those rules in the frontend would drift from the real ones, so `preview_app_rule` runs an unsaved rule through `window_view` and `prepare_for_discord` with an invented window title (`Page title`, `main.py - my-project`). A real title would be personal data on screen, and the app may not be open. The answer also says which placeholder works for the app and whether it can show titles, so the frontend lists no categories or browsers of its own. For a game that is left to Discord it says so, because a rule for such a game is not used and a preview would promise something friends never see.

The name of a Discord application the user entered is not looked up while they type; the preview then shows the app's name in its place.

### A switch for titles that never returns to "follow the setting"
"Default / Show / Hide" needed a tooltip for each option. The switch shows what happens now and saves `true` or `false` once it is used. Turning it off has to stay `false`: saved as "follow the setting", a later change in Settings would publish a title the user had hidden here. Following the setting again means adding the app again, which nobody is expected to need.

### A native dialog
`<dialog>` with `showModal()` keeps the keyboard inside, closes with Escape and gives focus back. The previous picker did this by hand, and only partly.

## Risks / Trade-offs

- **A real app outside the catalog starts folded** → the search finds it, opening it moves it to "Open now", and adding it to the catalog fixes it for everyone.
- **Someone who emptied the second line to show only the name now sees the activity** → a first line of their own keeps the second one empty. The text holds no title unless they share titles.
- **People who know the old names** → the sentence under the choice says what each mode does.
