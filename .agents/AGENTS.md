# Project Customization Rules

- **Language Policy**: Always communicate, reply, and interact in English, even when the user writes in another language.
- **Documentation & Code**: Everything that lands in the repository is English only: identifiers, code comments, log messages, user-facing strings (UI, tray menu, Discord presence text), commit messages, OpenSpec artifacts, and markdown documentation (.md). When touching code that still has non-English text, translate it.

## Security and Privacy (Top Priority)

Security is of the utmost importance in this project and overrides convenience and speed. Nothing insecure, and nothing private to any developer, contributor, or maintainer, may land in the repository, its history, CI logs, issues, pull requests, or published artifacts.

- **No credentials in the repository.** Never commit or paste API keys, tokens, signing keys, passwords, Discord Application IDs or other developer credentials (as defined by the provider's terms), `.env` files, or certificates. Not in code, config, `apps.json`, tests, docs, examples, screenshots, or OpenSpec artifacts. Use placeholders (`<your application id>`) in docs.
- **Secrets come from the environment.** Builds read secrets from environment variables; CI reads them from GitHub Actions secrets. Never print a secret's value in logs, build output, panics, or error messages.
- **No personal data.** Never commit personal emails, real names beyond the license and author fields, local paths with usernames, machine names, IPs, Discord usernames or friend lists, chat content, or raw screen recordings. Captured samples used in tests must be scrubbed.
- **Check before every commit.** Review the full diff for credentials and personal data (`git diff --cached`, and `git grep` for long numeric IDs and key-like strings). If a secret was ever committed, treat it as leaked: remove it, rotate or replace it where possible, and tell the maintainer; removing it from history is the maintainer's decision.
- **Least privilege.** New dependencies, network requests, permissions, and Tauri capabilities need a stated reason. Prefer read-only scopes and pinned versions (GitHub Actions pinned by commit SHA).
- **Window titles are personal data.** Title text reaches a presence field only through `publishable_title` in `domain/title_privacy.rs`, for generated presences and rule placeholders alike. A new catalog category shows no title until it is added to the title-capable set on purpose. A browser gets a `Normal` rule in `classify_browser_window` (`domain/browser.rs`) only with a captured title that shows it marks private windows; every other browser stays `Unknown` and never shows a page title.
- **When in doubt, stop and ask** the maintainer instead of guessing.

## Rust Backend Architecture (Clean Architecture)

`src-tauri/src/` follows Clean Architecture. Dependencies point inward only: `interface` → `application` → `domain`, and `infrastructure` → `application`/`domain`.

| Layer | Contains | May depend on |
|---|---|---|
| `domain/` | Entities and pure rules: `AppRule`, `PresenceData`, `Settings`, rule/catalog matching, window-title parsing, presence formatting | `std`, `serde` only |
| `application/` | Use cases (presence engine, window watcher, shared state, rule edits, updates) and the **ports** they need: `ActivitySource`, `UiNotifier`, `ConfigStore`, `EngineLookups`, and the update ports | `domain`, `log`, `chrono`, `tokio` primitives |
| `infrastructure/` | **Adapters**: Discord IPC, Win32 and Linux activity detection, the Claude Code hook listener and files, `tauri-plugin-store`, HTTP, the logger | `application`, `domain`, external crates |
| `interface/` | Tauri commands, tray, and `UiNotifier`: thin mapping between the frontend and use cases, no business logic | `application`, `domain`; `infrastructure` for the calls named below |
| `lib.rs` | Composition root: builds adapters and wires them into use cases | everything |

- `tests/integrity/layers.rs` fails when `domain/` or `application/` import something they must not. Fix the import; never weaken the test.
- A command may call an `infrastructure/` function directly when there is no rule to apply: autostart, process list, platform status, and the Claude Code hook files and listener. Do not add a use case that only passes a call on.
- A new port needs a reason: a second implementation, an operating system split, or a test that needs a fake.
- **Discord connection:** `infrastructure/discord.rs` is the only module that knows how to talk to Discord. The rest of the app sends `EngineCommand`s through `application/discord.rs` and receives `DiscordEvent`s.
- **Presence engine** (`application/engine.rs`): every event updates the state, `decide` in `domain/decision.rs` picks what is shown, `refresh` publishes it, and the settle delay and the rate limit are deadlines in the loop. A change to when something is shown needs a test in `tests/unit/engine/`, which runs the loop with a paused clock (`support.rs`). Everything about one window (hidden or shown, text, images) is `WindowView` in `domain/window_presence.rs`.
- Tasks are started by `lib.rs` and `infrastructure/`, never by `application/`. Never call `tokio::spawn` from Tauri's `setup`: it compiles and passes the tests, then crashes at launch; use `tauri::async_runtime::spawn`.
- `UiNotifier` gets finished data and must not read `AppState`: a caller may hold its lock.
- The frontend contract (Tauri command names, argument names, payload shapes, event names) is owned by `interface/` and only changes through an OpenSpec change.
- OS-specific code lives only in `infrastructure/`, behind a port, gated with `#[cfg(target_os = "…")]` at module level.
- Parsers for external output (D-Bus replies, CLI output, Win32 strings) are pure functions next to their adapter, unit-tested with captured samples.
- Every domain and application rule has unit tests that run with `cargo test` without Tauri, Discord, or a desktop session.
- **Matching a program to a rule or a catalog entry** goes through `domain/rule_match.rs` (which rule applies), `domain/priority.rs` (which running program Priority list mode, "My list first" in the interface, shows) and `domain/catalog.rs` (who owns an executable); names are compared only with `normalize_process_name` in `domain/app_name.rs`. Never compare process names by hand. Each executable in `apps.json` has one owner (`tests/integrity/catalog_executables.rs`). The frontend counterpart is `src/apps/catalog.ts`.
- **Installed apps** (`infrastructure/installed_apps/`): paths, launch arguments and platform ids stay in that module; `FoundApp` has no field for them, the log gets counts, and errors shown to the user are fixed text. Offer an app that is not running only when its process name is certain.
- **Saved files** (`infrastructure/store.rs`): `tauri-plugin-store` ignores a file it cannot read and later writes over it, also when the app closes. `TauriConfigStore::open` protects such files, so nothing may open a store before it, and a new store file is added to it. Its tests run a mock app with a temporary data folder; never point one at the real one.
- Tests are grouped by feature. A module's unit tests live in its own `mod tests`; when they outgrow one file they move to a directory with one file per feature and shared builders in `support.rs` under `src-tauri/tests/unit/<module>/`, included from the module with `#[path]` so they can still test private functions (see `tests/unit/window/`). Checks across repository files (same version everywhere, every catalog and language icon exists) live in `src-tauri/tests/integrity/`, one module per feature in a single test binary. A new feature adds a file and registers it in that directory's `mod.rs` or `main.rs`.
- The plan to tie the lifetime of the Claude Code hooks to the app was archived without being implemented, in `openspec/changes/archive/2026-12-05-claude-code-hooks-lifetime/` (its delta specs were not merged); it needs a new OpenSpec change.

## Frontend (React Compiler)

`src/` is built with the React Compiler (`babel-plugin-react-compiler`), which auto-memoizes every component and hook. On Vite 8 / `@vitejs/plugin-react` 6 it runs through `@rolldown/plugin-babel` with `reactCompilerPreset()` in `vite.config.ts`; plugin-react 6 silently ignores the old `react({ babel })` option.

- An `assert-react-compiler` plugin in `vite.config.ts` fails `vite build` (and `tauri build`) when no module imports `react/compiler-runtime`. If it fires after a dependency bump, fix the compiler wiring; never remove the guard.
- Keep `@babel/core` on 7.x: compiler 1.0 skips components with destructuring defaults (`{ size = 24 }`) under Babel 8. Revisit when a compiler release supports Babel 8.
- Do not add `memo`, `useMemo`, or `useCallback` for performance; the compiler handles it. Existing calls may stay.
- Follow the Rules of React: no mutation of props, state, or values used in render; hooks only at the top level.
- The compiler silently skips any function it cannot compile, which drops its memoization. Compiler 1.0 cannot compile `try { … } finally { … }` or conditional / logical expressions (`?:`, `&&`, `||`, `??`, `?.`) inside a `try` block: move the `finally` body after the `try/catch`, and compute conditions before the `try`.
- Fonts ship with the app (`@fontsource-variable/inter` and `@fontsource-variable/space-grotesk`, imported in `src/globals.css`). The security rules in `tauri.conf.json` block styles and fonts from other servers, and only in the installed app, so a remote one looks fine in `tauri dev`; `tests/integrity/window_files.rs` keeps them out.
- Run `bun run compiler:check` after frontend changes; it fails and lists the file and line of any skipped function.

## Settings Numeric Controls

- Build numeric Settings fields as separate, non-overlapping value and stepper regions. Center the editable value and size its region for the largest value allowed by the configured bounds.
- Use a distinct theme-aware stepper rail with two equal stacked increment/decrement buttons and a visible divider.
- Hover feedback must never translate or resize the buttons. During press, animate only an inner chevron wrapper; retain stationary outer bounds and respect `prefers-reduced-motion`.
- Preserve editable drafts, accessible action labels, disabled states at the configured bounds, and bounded pointer and keyboard stepping.

## Continuous Integration

- `.github/workflows/verify.yml` runs the cross-platform verification matrix on pushes to `main` and `dev`, and on pull requests targeting either branch. Keep these branch filters aligned with the repository's development and release flow.
- `bun run test` runs all frontend unit tests under `tests/`; CI uses this aggregate command so new test files are included automatically.
- `.github/workflows/linux-appimage.yml` builds and uploads a Linux AppImage on pushes to `main`, `dev`, and feature/fix branches, and can be started manually with workflow dispatch.
- `.github/workflows/linux-appimage-image-test.yml` is a temporary test-branch workflow; it runs the React Compiler check, frontend build/tests, Rust formatting/tests, and uploads a short-lived test AppImage without a shared ID secret. It builds with `--debug`, because only development (debug) builds let the tester enter their own Application ID in Settings; a released build always uses the ID it was built with. It must not embed or log any developer's Application ID.

## Planning & Task Workflow (OpenSpec)

All planning in this repository goes through OpenSpec (`openspec/`). Tasks live in the change's `tasks.md` — never only in a chat plan, a TODO list, or an ad-hoc file.

- **Explore** (optional): `/opsx:explore` (skill `openspec-explore`) to think through an idea before committing to a plan.
- **Plan → propose**: any change that needs a plan (feature, behavior fix, refactor, multi-file change) starts with `/opsx:propose` (skill `openspec-propose`), producing `openspec/changes/<name>/` with `proposal.md`, `design.md`, `specs/`, and `tasks.md`.
- **Plan mode**: when an agent plan mode is used (e.g. Claude Code), the approved plan's first step is creating the OpenSpec change; from then on `tasks.md` is the source of truth for the work.
- **Implement → apply**: `/opsx:apply` (skill `openspec-apply-change`); tick `- [x]` in `tasks.md` as each task is completed.
- **Scope changes**: update the artifacts with `/opsx:update` (skill `openspec-update-change`) before writing more code.
- **Finish → archive**: `/opsx:archive` (skill `openspec-archive-change`) once all tasks are done, so delta specs merge into `openspec/specs/`. Archive in the same pull request that ships the change: `openspec/changes/` lists only work in progress, and `openspec list` should be empty on `main` between changes. After archiving, replace the generated `TBD` purpose of any new spec.
- **Keep this file current**: every `tasks.md` ends with a task to update `.agents/AGENTS.md` when conventions, workflows, or reference docs changed (enforced by the `rules.tasks` in `openspec/config.yaml`).
- **Exempt**: trivial edits (typos, one-line fixes, comment or wording tweaks) may skip OpenSpec.

## Project Documentation & Guidelines

Here are the key reference documents for this project:

- [DESIGN.md](../docs/DESIGN.md): Defines the visual design system tokens (colors, typography, spacing, etc.) using a Neo-Brutalist Arcade theme inspired by Discord's gaming-native palette.
- [HowItWorks.md](../docs/HowItWorks.md): Diagrams of the presence flow, the backend layers, and the app picker (`docs/diagrams/`). Update the diagrams in the same pull request when that flow changes.
- [SettingRichPresence.md](../docs/SettingRichPresence.md): **IMPORTANT** Contains instructions and reference documentation on how to set up and update Discord Rich Presence within the application.
- [Icons.md](../docs/Icons.md): Explains the single-source icon architecture — how `icon_url` in `apps.json` is rendered by the React UI and sent to Discord by the Rust engine — and how icons are generated from theSVG through `scripts/icon-sources.json` (`npm run assets:generate`).
- [Games.md](../docs/Games.md): Games that Discord shows by itself are never published. Which ones is decided by `src-tauri/assets/games.txt`, generated with `npm run games:generate` (never edited by hand, never with Discord Application IDs). An entry in `apps.json` wins over it, so never add a game there. A program is asked about through `AppCatalog::is_game`; paths and launch arguments used for it are never logged, stored, or sent.
- [Releasing.md](../docs/Releasing.md): Signing key, release workflow, and in-app updates. The version lives in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, must be the same in all three, and must match the release tag (`node scripts/check-release.mjs`). Never commit the private key. The Discord Application ID is a developer credential under Discord's Developer Terms and is never committed (not in code, `apps.json`, docs, or examples): builds read it from the `DISCORD_CLIENT_ID` environment variable, or from a git-ignored `.env` at the repository root when the variable is not set (`src-tauri/build.rs`; `.env.example` holds only a placeholder), and releases get it from the repository secret of the same name. To release, follow the `release-tauri-app` skill (`.claude/skills/release-tauri-app/SKILL.md`): every release adds a `CHANGELOG.md` section covering every feature and fix since the last tag and a newly designed banner in `docs/banners/` (`node scripts/render-banner.mjs`, `node scripts/release-notes.mjs`).
- [README.md](../README.md): The only README, in English. Do not add language-suffixed copies (`README.en.md`, `README.pt.md`).
- [CONTRIBUTING.md](../CONTRIBUTING.md): Contributor guide (build, add an app to `apps.json`, add an icon, checks, OpenSpec workflow). Keep it in sync when those workflows change.
- [LICENSE](../LICENSE): MIT License (copyright João Camilo Mallmann). Contributions are accepted under it; logos in `public/assets/icons/` stay trademarks of their owners.
- [Guides](../public/guides/): Static SEO/GEO guide pages (`openspec/specs/guides`). New guides copy `public/guides/vscode-discord-rich-presence/index.html` (its top comment documents each section), use only `public/guides/_shared/guide.css`, state only facts from the repo docs, and get registered in `public/sitemap.xml`, `public/llms.txt`, and the hub `public/guides/index.html`.
- [openspec/specs/](../openspec/specs/): Current capability specs; archived changes live in `openspec/changes/archive/`.
