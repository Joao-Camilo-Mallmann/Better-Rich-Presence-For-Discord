## 1. Backend

- [x] 1.1 Settings are saved before they are applied, and the store keeps the old value when writing fails
- [x] 1.2 `may_be_a_game` in the preview, from `is_game_by_name`
- [x] 1.3 No presence is reported while nothing is shown
- [x] 1.4 Requests to Discord end after `ANSWER_TIMEOUT`; one-character text and long image links
- [x] 1.5 Names from editor titles pass `contains_sensitive_text`
- [x] 1.6 Store apps by their own program; missed polls are skipped; no panic when the terminal is gone

## 2. Apps view

- [x] 2.1 The second click of a double click does not reach another control
- [x] 2.2 The draft lives in the row; searched-out rows stay mounted; a closed row says "Changes not saved yet"
- [x] 2.3 Focus after Remove, a typed position, and a move to either end
- [x] 2.4 The placeholder goes to the line last typed in or clicked
- [x] 2.5 The note for file names that games share

## 3. Other views

- [x] 3.1 Fonts from npm; nothing from Google Fonts, and no font as a `data:` address
- [x] 3.2 Failed saves of Share and the presence mode are reported
- [x] 3.3 Settings: scroll padding for the save bar, and a true message for a failed save
- [x] 3.4 Now view: no invented profile, dimmed while not connected

- [x] 3.5 Now view: "Friends see nothing right now" while nothing is sent; the window listens before it asks
- [x] 3.6 Saves of settings run one after the other; the line for placeholders is part of the draft; a removal leaves the focus in the search

## 4. Verification

- [x] 4.1 `cargo fmt --all --check`, `cargo clippy`, `cargo test --locked`
- [x] 4.2 `bun run test`, `bun run build`, `bun run compiler:check`
- [x] 4.3 Each defect reproduced before and absent after, in a browser with sample data
- [x] 4.4 The built pages under the installed app's security rules load both fonts
- [x] 4.5 `openspec validate fix-review-findings --strict`
- [ ] 4.6 In the installed app: the fonts, and Share off with Discord open
- [x] 4.7 A Store app in front, switched on and off in the list

## 5. Documentation

- [x] 5.1 Wrong statements in README, guides, landing page, `llms.txt`, CONTRIBUTING, `docs/HowItWorks.md` and `docs/Icons.md`
- [x] 5.2 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise)
