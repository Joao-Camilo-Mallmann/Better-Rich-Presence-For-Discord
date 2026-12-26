## 1. Text of a rule that was never edited

- [ ] 1.1 The generated activity for every rule with the default text, with tests for empty lines, the old "Working", a renamed app, and a first line of the user's own

## 2. Add app

- [ ] 2.1 `groupApps` with its order of groups and tests
- [ ] 2.2 The picker as a native dialog with the groups, "Other programs" folded, and focus kept and given back

## 3. Apps view

- [ ] 3.1 Mode names with their sentences, "Your list", "Nothing to set up"
- [ ] 3.2 Order controls only where order has an effect
- [ ] 3.3 Rows: "Hidden from Discord", "Automatic text", placeholders in words, a letter for a missing icon
- [ ] 3.4 The added or picked app opens with its note; "More options" open when in use; Save keeps the switch
- [ ] 3.5 The new mode names in the Now and Settings views

## 4. Verification

- [ ] 4.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`
- [ ] 4.2 `bun run test`, `bun run build`, `bun run compiler:check`
- [ ] 4.3 Keyboard and focus checks in a browser with sample data, at 360, 420 and 640 px
- [ ] 4.4 `openspec validate redesign-apps-screen --strict`
- [ ] 4.5 In the running app: add, hide, move, edit and remove an app

## 5. Documentation

- [ ] 5.1 `docs/DESIGN.md`, `docs/Games.md`, README, guides, landing page and `llms.txt` use the new names; new pictures of the Apps view
- [ ] 5.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
