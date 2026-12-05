## Context

Every 2 seconds the watcher reads the foreground window's process name and title and hands them to the engine (`services/engine.rs`, `resolve_window_presence`). Two paths turn the title into Discord text:

- **Generated presence** (`build_fallback_presence` → `format_app_presence` in `services/app_registry.rs`): for the catalog categories `browser`, `productivity`, `design`, `developer` and `media`, the text before the last ` - ` of the title is appended to the activity (`Working on <subject>`).
- **Rule presence** (`build_presence_from_rule`): `{title}` is replaced with the raw title, and for a non-editor app `{file}` is replaced with the generated activity line.

The only private-window protection is `is_private_browsing_title` in `domain/browser.rs`, a list of English substrings, checked only when no rule matches.

The audience of a Discord presence is everyone who shares a server with the user. A security review found two problems, both on by default:

1. Titles carry personal data (email addresses in mail clients and webmail tabs, `user@host` and paths in terminals, hosts and addresses in SSH/SFTP tools) and it is published as is.
2. Private-window detection cannot work as written. Chrome, Chromium and Brave give a private window the same title as a normal one (checked in the Chromium and brave-core sources during the review; the `(Incognito)` text exists only in the accessible name). Firefox appends a suffix that is translated (`— navegação privativa`). Edge inserts `[InPrivate]`. Vivaldi and Opera are Chromium-based and are reported to behave like Chrome; Opera GX, Helium and Arc were not verified.

Constraints: `domain/` depends on `std` and `serde` only (no regex crate); the frontend contract changes only through this OpenSpec change; nothing personal may land in tests or docs.

## Goals / Non-Goals

**Goals:**

- No window-title text reaches Discord unless the user asked for it.
- Apps whose titles are mostly personal data never publish them.
- A private browser window never publishes its page title, on any path, in any language. When the app cannot tell, it assumes private.
- One decision point for "may this title be published", shared by the generated path and the rule path.

**Non-Goals:**

- Editor and IDE presences (file name, workspace, language badge) stay on by default.
- Claude Code presence content (chat title, project name, branch) and the lifetime of the Claude Code hooks: findings 3 and 4 of the review, separate changes.
- The `apps.json` collision where 49 entries list `chrome.exe` and the first match wins. Today it makes Chrome show `Looker Studio (web) · Analyzing data`. It must not be fixed before this change ships, because fixing it first would publish Chrome tab titles, incognito included.
- Detecting private windows by anything other than the title (UI Automation, accessibility APIs).

## Decisions

### 1. Title text is opt-in: `share_window_titles`, default `false`

`Settings` gains `share_window_titles: bool` with `#[serde(default)]`, so settings saved by earlier versions read as `false`. With it off, a generated presence is the app name plus the category's generic activity.

Alternatives considered:

- *Keep titles on and only redact.* Rejected. Redaction finds structured identifiers. It cannot find a person's name, a diagnosis in a page title, or a client name in a document title.
- *One switch per category.* Rejected. More UI for little gain; a rule already gives per-app control.

### 2. One pure decision function in `domain/title_privacy.rs`

A new module holds the policy, with no dependency beyond `std`:

- `contains_sensitive_text(text) -> bool`
- the category sets: *title-capable* (`browser`, `productivity`, `design`, `developer`, `media`) and *never-title* (`terminal`, `remote`, `mail`, `communication`, `security`)
- `publishable_title(title, category, browser_privacy, source) -> &str`, which returns the title or `""`. `source` is `Generated { share_window_titles }` or `RulePlaceholder`.

The engine computes the publishable title once per snapshot and passes it to `format_app_presence` and to the `{title}` replacement. `format_app_presence` already returns the generic activity for an empty title, so it only gains the three new category labels. The raw title is still used for editor and IDE parsing, browser disambiguation and private-window classification.

`{file}` in a rule for a non-editor app resolves to the generated activity line (existing behavior, `fallback_file` in `build_presence_from_rule`), so it follows the generated rules without extra code.

### 3. Sensitive-text check: withhold, do not mask

`contains_sensitive_text` scans characters; no regex. It flags:

| Pattern | Catches |
|---|---|
| `@` with a letter or digit on both sides | `user@example.com`, `user@devbox` |
| `:` directly followed by `/` or `\` | `https://…`, `C:\…`, `D:/…`, `MINGW64:/c/…` |
| dotted host followed by `/` | `example.com/reset`, `192.168.0.1/login` |
| `\\` followed by a non-space character | `\\server\share` |
| `/` or `~/` not preceded by a letter or digit, followed by a letter, digit, `.` or `_` | `/home/user`, `~/clients` |
| four dot-separated groups of 1 to 3 digits | `203.0.113.7` |

On a hit the whole title is withheld. Masking only the match (`Invoice for *** - March`) leaves the surrounding text, which is often just as identifying, and is easy to get wrong. A false positive (`Node.js/Express`, a version like `1.2.3.4`) costs a generic label, which is acceptable.

This check is the second line of defence. It does not recognise names or subjects; decision 1 is what protects those.

### 4. Private windows: per-browser classification that fails closed

`domain/browser.rs` gains `WindowPrivacy { Normal, Private, Unknown }` and `classify_browser_window(browser_id, title)`. Zero-width characters (U+200B, U+200C, U+200D, U+2060, U+FEFF) are removed first and comparison is case-insensitive.

| Browser id | `Normal` | `Private` | Otherwise |
|---|---|---|---|
| `firefox`, `librewolf`, `zen` | last separator-delimited segment is exactly the brand label | brand label appears but is not exactly the last segment | `Unknown` |
| `edge` | last segment is `Microsoft Edge` and no marker | title contains `InPrivate` or `[Guest]` | `Unknown` |
| `torbrowser` | never | always | |
| any other id | never | title has a legacy marker | `Unknown` |

The Firefox rule works in every locale because it does not read the suffix: a normal window always ends with the brand, a private window always has something after it. A browser gets a `Normal` rule only when there is evidence that it marks private windows in the title. Everything else is `Unknown`, and `Unknown` never publishes a page title.

`extract_browser_subject` takes the browser id and returns `None` unless the window is `Normal`. `is_private_browsing_title` stays as the legacy-marker helper used by the classifier.

Titles captured on Windows 11 with throwaway profiles and a page titled `Sample Page`:

| Browser | Normal | Private | Guest |
|---|---|---|---|
| Chrome 158 | `Sample Page - Google Chrome` | `Sample Page - Google Chrome` | `Sample Page - Google Chrome` |
| Helium 158 | `Sample Page - Helium` | `Sample Page - Helium` | not captured |
| Edge 158 | `Sample Page - Profile 1 - Microsoft Edge` | `Sample Page - [InPrivate] - Microsoft Edge` | `Sample Page - [Guest] - Microsoft Edge` |

Edge puts U+200B between `Microsoft` and ` Edge` in all three. Its title always carries the profile name before the browser name, so `extract_browser_subject` drops that segment too: a profile can be named after a person or an employer.

Firefox and Brave were not installed on the capture machine. The Firefox formats come from Mozilla's `browser.ftl`: `browser-main-private-window-title` is `{ -brand-full-name } Private Browsing` in en-US and `{ -brand-full-name } — navegação privativa` in pt-BR, and on Windows and Linux that whole string is the suffix after the page title. Brave is `Unknown` on the strength of the brave-core source read during the review.

Engine behavior:

| Classification | No rule | Enabled rule |
|---|---|---|
| `Normal` | page title if opted in and not sensitive | `{title}` if not sensitive |
| `Private` | presence suppressed (as today) | rule text, `{title}` empty |
| `Unknown` | `Browsing the web` | rule text, `{title}` empty |

Alternatives considered:

- *Suppress the presence for `Private` even when a rule matches.* Rejected. The user wrote a rule for that browser, the static text reveals nothing about the page, and `Unknown` browsers cannot be suppressed anyway, so this keeps the two cases alike.
- *Read the accessible name through UI Automation to detect Chrome incognito.* Not in this change. It is Windows-only, adds a new OS surface, and needs its own review.

### 5. Catalog categories `terminal`, `remote`, `mail`

Category changes in `apps.json`, no entries added or removed:

- `terminal`: `terminal`, `iterm2`, `hyper`, `alacritty`, `warp`, `powershell`, `cmder`, `tabby`, `wsl` (from `developer`)
- `remote`: `putty`, `winscp`, `filezilla`, `teamviewer`, `anydesk` (from `developer`)
- `mail`: `outlook` (from `productivity`), `thunderbird`, `protonmail`, `gmail_app` (from `communication`)

`communication` joins the never-title set because chat titles hold other people's names and channel names. Its generated text is already generic; the change is that a rule's `{title}` no longer renders for it.

`database`, `data`, `gaming` and unlisted apps keep a generic activity in generated presences, as today, and a rule's `{title}` still works for them after the sensitive-text check.

### 6. Settings UI

A Privacy group in `src/pages/Settings.tsx` with one switch bound to `share_window_titles`, added to `EDITABLE_KEYS` and to the `Settings` type in `src/types.ts`. It is added as its own requirement in the `main-window` spec instead of modifying "Settings view", because the in-progress change `in-app-updater` already modifies that requirement. The hint under the rule templates in `AppRuleCard.tsx` says when `{title}` is left empty.

### 7. Per-app override on the rule

`AppRule` gains `share_window_title: Option<bool>` (`#[serde(default)]`, so saved rules read as "follow Settings"). The engine uses `rule.share_window_title` when it is set and `Settings.share_window_titles` otherwise, and passes the result to `title_context`. Nothing else in the title rules changes: the never-title categories, the browser classification and the sensitive-text check are applied after it, so an override can only widen sharing where the global switch could.

An app in the Apps tab always has a rule, and a rule with the picker's default text used to show only that text (`Working`). With sharing on for the app, such a rule now shows the generated activity (`Browsing GitHub`) when there is title text to show. A rule with custom text keeps its text and uses `{title}` or `{file}`.

The app card offers the choice only where it can have an effect: catalog apps in a title-capable category, and for browsers only `firefox`, `librewolf`, `zen` and `edge`. The card reads the category from `apps.json`; the list of browsers is repeated in the frontend and must match `classify_browser_window`. For every other app the card says why there is no choice.

Alternative considered: per-app only, without the global switch. The maintainer chose both: the global switch is the default and the card overrides it.

## Risks / Trade-offs

- **Visible downgrade for existing users** (`Browsing GitHub` becomes `Browsing the web`) → changelog entry, and one switch in Settings restores it for the browsers and categories that can be trusted.
- **Chrome, Brave, Vivaldi, Opera, Helium and Arc users never get page titles**, even after opting in → stated in the switch's help text and the changelog. See Open Questions.
- **Firefox in permanent private mode has no suffix**, and looks `Normal` → cannot be detected from the title. Titles are off by default, so this needs an explicit opt-in first; noted in the docs.
- **Title formats can change with a browser update** → the Edge, Chrome and Helium formats were captured from version 158; an unexpected shape falls to `Unknown`, which publishes no title.
- **Dropping Edge's profile segment can drop part of a page title** if a future Edge stops showing the profile name → the cost is a shorter page title, never extra text.
- **The sensitive-text check is a heuristic** → names and subjects pass; IPv6 literals outside a URL pass. The default-off setting is the main control.
- **Firefox on a platform that does not append the brand to the title** is `Unknown` and never shows page titles → acceptable; the app targets Windows and Linux, where the brand is appended.
- **Catalog order matters**: fixing the `chrome.exe` collision before this change would expose Chrome tab titles → recorded as a non-goal with the required order.

## Migration Plan

No data migration. A missing `share_window_titles` reads as `false`. Rolling back to an earlier version ignores the extra field. The unreleased 1.1.1 changelog section claims that private windows are never shown; it is reworded in this change to match what the code guarantees.

## Open Questions

- Should there be a second, clearly worded switch that lets a user publish page titles for browsers that cannot signal private windows, accepting that incognito titles would be published too? Not included; the safe behavior ships first.
- Should editor and IDE presences run the sensitive-text check on the workspace name (for example a remote workspace shown as `[SSH: host]`)? Left for the change that covers finding 4.
