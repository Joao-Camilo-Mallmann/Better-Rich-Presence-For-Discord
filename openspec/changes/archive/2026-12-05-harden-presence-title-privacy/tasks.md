## 1. Title privacy rules (domain)

- [x] 1.1 Add `src-tauri/src/domain/title_privacy.rs` with `contains_sensitive_text` (`std` only, no regex) covering the six patterns in design decision 3
- [x] 1.2 Unit-test each pattern with a positive sample, and the ordinary titles from the spec (`Roadmap Q3`, `TCP/IP basics`, `A/B testing, 24/7 support`) as negatives
- [x] 1.3 Add the title-capable and never-title category sets, with tests
- [x] 1.4 Add `publishable_title` (generated source with the setting, rule-placeholder source) and test every row of the engine-behavior table in design decision 4

## 2. Private-window classification

- [x] 2.1 Capture real window titles for normal and private windows: Firefox (en-US and one other language), Edge (normal, InPrivate, Guest), Chrome, Brave, Helium. Replace page titles, profile names and anything personal with neutral text before saving them as test samples. Done for Chrome, Edge and Helium (throwaway profiles, neutral page). Firefox and Brave are not installed on the capture machine: Firefox formats were taken from Mozilla's `browser.ftl` (en-US and pt-BR), Brave was not captured
- [x] 2.2 If a captured title contradicts design decision 4 (for example Edge), update `design.md` and the `browser-detection` delta before writing code. Edge Guest windows carry `[Guest]` and every Edge title carries the profile name; both are now in the design and the delta
- [x] 2.3 Add `WindowPrivacy` and `classify_browser_window` to `domain/browser.rs`, with zero-width character removal, tested against the samples from 2.1
- [x] 2.4 Make `extract_browser_subject` return `None` unless the window is `Normal`, and update its callers
- [x] 2.5 Replace the invented sample `Admin - Google Chrome (Incognito)` in the `private_and_incognito_titles_are_suppressed` test with captured formats

## 3. Setting

- [x] 3.1 Add `share_window_titles: bool` with `#[serde(default)]` to `Settings` in `models/types.rs`
- [x] 3.2 Extend the legacy-settings deserialization test: JSON without the field reads as `false`
- [x] 3.3 Confirm `update_settings` persists the field and the engine reads the new value without a restart

## 4. Engine wiring

- [x] 4.1 Add the `terminal`, `remote` and `mail` activities to `format_app_presence` (`Using the terminal`, `Working on a remote machine`, `Checking email`)
- [x] 4.2 In `build_fallback_presence`, pass the publishable title to `format_app_presence` instead of the raw title
- [x] 4.3 In `build_presence_from_rule`, replace `{title}` with the publishable title (rule-placeholder source) and build the non-editor `{file}` text from the generated-source publishable title; keep the raw title for editor and IDE parsing
- [x] 4.4 In `resolve_window_presence`, suppress on `WindowPrivacy::Private` when no rule matches, and do not suppress on `Unknown`
- [x] 4.5 Add engine tests for the scenarios in the `presence-display` delta (sharing off and on, never-title categories, sensitive text, private and unknown browser windows with and without a rule)

## 5. Catalog

- [x] 5.1 In `apps.json`, set category `terminal` for `terminal`, `iterm2`, `hyper`, `alacritty`, `warp`, `powershell`, `cmder`, `tabby`, `wsl`; `remote` for `putty`, `winscp`, `filezilla`, `teamviewer`, `anydesk`; `mail` for `outlook`, `thunderbird`, `protonmail`, `gmail_app`
- [x] 5.2 Check every place that lists or switches on categories (frontend, scripts, tests) and add the three new ones where needed

## 6. Settings UI

- [x] 6.1 Add `share_window_titles` to the `Settings` type in `src/types.ts`
- [x] 6.2 Add the Privacy group and the "Show window titles on Discord" switch to `src/pages/Settings.tsx`, with the help text from the `main-window` delta, and add the key to `EDITABLE_KEYS`
- [x] 6.3 Update the placeholder hint in `src/components/AppRuleCard.tsx` to say when `{title}` is left empty

## 7. Per-app override

- [x] 7.1 Add `share_window_title: Option<bool>` with `#[serde(default)]` to `AppRule`, and a test that a rule saved without the field reads as not set
- [x] 7.2 In `resolve_window_presence`, use the rule's choice when set and the setting otherwise
- [x] 7.3 In `build_presence_from_rule`, show the generated activity for a non-editor rule with default text when there is title text to show
- [x] 7.4 Engine tests for the "Each app can override the title-sharing setting" scenarios
- [x] 7.5 Add `share_window_title` to the `AppRule` type in `src/types.ts` and the "Window title" choice to `src/components/AppRuleCard.tsx`, offered only where the spec allows it

## 8. Verification

- [x] 8.1 `cargo test` in `src-tauri/`
- [x] 8.2 `bun run compiler:check` and `bun run build`
- [x] 8.3 `openspec validate harden-presence-title-privacy`
- [ ] 8.4 Manual check in the running app with the switch off, then on: Firefox normal and private window, Edge InPrivate, one Chromium-based browser, a terminal, a mail client, and a rule that uses `{title}`. Compare the Status Preview with what Discord shows
- [x] 8.5 Review the full diff for personal data in test samples and docs (`git diff --cached`, `git grep` for email addresses, user names and machine names)

## 9. Documentation

- [x] 9.1 Reword the unreleased `CHANGELOG.md` section: titles are off by default (breaking), which browsers can show page titles, which apps never show titles; remove the claim that private windows are never shown for every browser
- [x] 9.2 Update `README.md`, `public/LandingPage.html`, `public/llms.txt` and the guides in `public/guides/` wherever an example or claim shows page or document titles on Discord. Only `README.md` (new FAQ entry) and the Rich Presence guide's privacy list needed text; the landing page, `llms.txt` and the other guides show no page or document titles
- [x] 9.3 Add `terminal`, `remote` and `mail` to the category list in `CONTRIBUTING.md`, with one line on what each means for title text
- [x] 9.4 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise). Added `title_privacy.rs` to the migration status and a rule on window-title text under Security and Privacy
