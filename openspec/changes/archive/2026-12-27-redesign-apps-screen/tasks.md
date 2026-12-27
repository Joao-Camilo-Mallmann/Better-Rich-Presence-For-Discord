## 1. Text of a rule that was never edited

- [x] 1.1 The generated activity for every rule with the default text, with tests for empty lines, the old "Working", a renamed app, and a first line of the user's own

- [x] 1.2 The user's name for a renamed editor, with tests
- [x] 1.3 "Playing …" for media apps, with the artist and the song for Spotify, with tests

## 2. Add app

- [x] 2.1 `groupApps` with its order of groups and tests
- [x] 2.2 The picker as a native dialog with the groups, "Other programs" folded, and focus kept and given back

## 3. Apps view

- [x] 3.1 Mode names with their sentences, "Your list", "Nothing to set up"
- [x] 3.2 Order controls only where order has an effect
- [x] 3.3 Rows: "Hidden from Discord", "Automatic text", placeholders in words, a letter for a missing icon
- [x] 3.4 The added or picked app opens with its note; "More options" open when in use; Save keeps the switch
- [x] 3.5 The new mode names in the Now and Settings views
- [x] 3.6 Failed saves are reported and dropped; typed text survives picking another app
- [x] 3.7 One list of apps that can run Claude Code on both sides, compared by `cargo test`

- [x] 3.8 `preview_app_rule` with `domain/rule_preview.rs`, tested for every editor, the browsers that may show titles, terminals, mail, unknown apps and own text
- [x] 3.9 The editor: preview, "Automatic" or "My own", switch for titles, one placeholder button, Name under "More options", Done until something changes

## 4. Verification

- [x] 4.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`
- [x] 4.2 `bun run test`, `bun run build`, `bun run compiler:check`
- [x] 4.3 Keyboard and focus checks in a browser with sample data, at 360, 420 and 640 px
- [x] 4.4 `openspec validate redesign-apps-screen --strict`
- [ ] 4.5 In the running app: add, hide, move, edit and remove an app

## 5. Documentation

- [x] 5.1 `docs/DESIGN.md`, `docs/Games.md`, README, guides, landing page and `llms.txt` use the new names; new pictures of the Apps view
- [x] 5.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
