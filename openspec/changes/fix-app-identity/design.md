# Design

## Context

Baseline for all four changes: `main` with `dev` merged. That combination was built and tested in a scratch copy: it merges without conflicts and all 221 tests pass (215 unit, 6 integrity).

### Roadmap

```mermaid
flowchart TD
  P0["Phase 0: merge dev, close open changes, CI green on Windows and Ubuntu"] --> C1["1. fix-app-identity"]
  C1 --> C2["2. layer-rust-backend: move code, no behavior change"]
  C2 --> C3["3. simplify-presence-engine: tests first, then less code"]
  C3 --> C4["4. add-app-discovery: installed apps in the picker"]
```

Each change is its own pull request and is archived in it. A change starts only after the previous one is merged. Changes 2 and 3 are separate because "no behavior change" and "simplify the engine" need different proof: the first is reviewed as moves, the second against loop tests that do not exist yet.

### How the contributor's architecture proposal maps to the changes

| Proposal row | Decision | Where |
|---|---|---|
| `commands/system.rs`: separate discovery from process scanning | Accept | 2 splits the file, 4 adds discovery |
| `services/`: unified discovery service | Adapt: pure merge in `domain/`, OS code in `infrastructure/`; `services/` goes away | 2, 4 |
| Windows discovery from system sources | Accept: the shell's AppsFolder only | 4 |
| Linux discovery from `.desktop` files | Accept: through `gio` | 4 |
| `models/types.rs`: model for discovered apps | Adapt: lives in `domain/discovery.rs` | 4 |
| `app_registry.rs`: better app-to-process mapping | Accept | 1 |
| `apps.json` is a catalog, not the list of installed apps | Accept | 1, 4 |
| `ProcessPicker.tsx` becomes an application picker | Accept | 4 |
| `useAppRules.ts` stays independent from discovery | Accept, already true | none |
| `Apps.tsx`: unified list, search, filters | Adapt: they live in the picker; the page keeps its search | 4 |
| `AppRule`: stable identity and list of executables | Adapt: resolved from the catalog, not stored (decision D1) | 1 |

The rule "keep a generic identity instead of a wrong catalog entry" from the identity diagram is this change.

## Goals / Non-Goals

**Goals:** one owner per executable; one matcher for every place that asks "which rule is this program?"; no change to saved files.

**Non-Goals:** matching programs outside the catalog by several names; telling a web app apart from its browser; moving existing code between layers (change 2).

## Decisions

### 1. One owner per executable, enforced by a test

| Executable | Owner | Loses the name |
|---|---|---|
| `chrome` | `chrome` | 48 web apps |
| `node` | `nodejs` | `nextjs`, `nuxt`, `expo`, `reactnative` |
| `excel` | `excel` | `excel_analysis` |
| `soffice` | `libreoffice_writer` (as today) | `libreoffice_calc`, `libreoffice_impress` (keep `scalc.exe`, `simpress.exe`), `openoffice` |
| `discord` | `discord` | `midjourney` |
| `figma` | `figma` | `figjam` |
| `acrobat` | `acrobat` | `adobeacrobat_reader` (keeps `acrord32.exe`) |

The entries stay because rules and icons can refer to them by id. Alternative: rank candidates at run time. Rejected: it needs the same logic in Rust and TypeScript, and a data fix makes both correct at once.

### 2. One matcher

The catalog builds one map (normalized executable to entry) when the app starts. The matcher is a plain function over the rule list:

`match_rule(rules, catalog, program) -> Option<(index, enabled)>`, where `program` holds the resolved name, the raw name and the aliases.

1. All names of the program are compared exactly first. An exact match wins over a catalog match, also when that rule is disabled.
2. Otherwise a rule matches when its name and one of the program's names belong to the same catalog entry.
3. Within one step an enabled rule wins over a disabled one, then list order decides.
4. `claude_code` is a reserved id and never matches a process.
5. **Browser forks.** This rule applies only when browser detection renamed the program to a different catalog entry (`chrome.exe` to `helium`, `firefox` to `torbrowser`). Then only the resolved name can match a rule. The raw name and the aliases are left out, because on Linux they name the original browser and would let a Firefox rule show Tor Browser. If the resolved name matches nothing, a disabled rule with exactly the raw name or an alias still hides the program, as today. In every other case, such as `msedge.exe` to `edge` or a wrapper found through its alias, all names count.

Rule 5 changes one combination on purpose: a disabled `helium` rule hides Helium also when an enabled `chrome.exe` rule exists. Today the Chrome rule cancels it.

Normalizing means trim, lowercase, remove one `.exe`. The Linux `.bin` suffix stays in Linux detection, which passes the shorter name as an alias, including in the process scan where aliases are missing today.

In the priority scans the matcher picks the rule with the lowest index. When several programs match it, the focused one wins, then the one with the lowest process id, so the result does not change between polls. The scan still returns **all** process ids of the chosen program: apps with many processes need them to find the window title. Both scans resolve browser forks before matching.

Category and title privacy keep using the detected program, never the rule.

```mermaid
flowchart TD
  P["Detected program: resolved name, raw name, aliases"] --> E{"Rule with exactly one of these names?"}
  E -->|yes| R["Use that rule, enabled or disabled"]
  E -->|no| C{"Rule for the same catalog entry?"}
  C -->|yes| R
  C -->|no| G["No rule: catalog name if it has one owner, else the program's own name"]
```

### 2b. Two lookups in the frontend

`findByExecutable` serves the picker and the rule card; `findByIdOrExecutable` serves icons. They must stay separate: after decision 1, entries such as `make`, `render` and `expo` have an id but no executable, and an id lookup would give an unrelated program named `make` that entry's name.

### 3. Nothing new is stored in a rule (D1)

| | From the catalog (recommended) | Stored `executables` list |
|---|---|---|
| Existing rules benefit | At once | After an edit or a migration |
| Programs outside the catalog | One rule per executable | Covered |
| Going back to v1.1.1 | Nothing lost | List removed at the first edit |
| Needs UI | No | Yes |

A stored list can be added later without undoing this. Process ids are never stored: they change at every start.

### 4. Repair of wrongly named rules

The picker saved Chrome as "Looker Studio (web)" and Excel as "Excel (Data Analysis)". When rules load, a rule for `chrome` or `excel` with exactly that name and unchanged default text gets the right name. Rules with edited text are not touched.

## Risks / Trade-offs

- [Ignored Edge rules start working and may show titles] The user chose that setting; a release note says so.
- [One rule now covers more programs] An exact rule still wins, so separate rules keep working.
- [Two maintainers edit the catalog at once] The integrity test names both entries that claim an executable.
- [56 entries match nothing] They never matched correctly. `README.md` must not count them as detected apps.

## Tracked separately

These two answer questions raised by the maintainers. They do not block any change and are not tasks here:

- Run the current app against Discord's new Rust client (Phoenix, early access) on Windows: first connection, Discord restart, quick reconnect. If it fails, the fix is its own change in the Discord adapter.
- Open Discord's current Developer Terms and Developer Policy and check their dates. The December 2026 policy announcement lists nothing about Rich Presence, but the developer pages could not be read automatically.

## Maintainer decisions

Accepted as recommended on 2026-12-25.

- **D1**: resolve executables from the catalog (recommended) or store them in the rule, as the contributor proposed.
- **D4**: when a rule starts matching a browser, a private window shows the app's name without its title. Recommended: accept, because `presence-display` already requires this for every browser rule and Chrome and Firefox rules behave this way. The stricter choice, hiding private windows even when a rule exists, changes that requirement for all browsers and would be its own change.
