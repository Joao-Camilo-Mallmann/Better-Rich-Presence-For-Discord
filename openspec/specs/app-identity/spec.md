# app-identity Specification

## Purpose
Defines how a running program is matched to its catalog entry and to the user's rule, so that each executable has one owner and one entry in the list covers every program of an app.
## Requirements
### Requirement: Each catalog executable has one owner
Every executable name in `apps.json`, compared without case and without a trailing `.exe`, SHALL belong to exactly one entry. An entry MAY have an empty `executables` list when it cannot be told apart from the program that hosts it.

#### Scenario: Chrome is Chrome
- **WHEN** `chrome.exe` is focused, its window title is `Sample Page - Google Chrome` and no rule matches it
- **THEN** the presence uses the `chrome` entry and `state` is `Browsing the web`

#### Scenario: Excel is Excel
- **WHEN** `excel.exe` is focused and no rule matches it
- **THEN** the presence uses the `excel` entry in the category `productivity`

#### Scenario: A shared name is added by mistake
- **WHEN** an entry lists an executable that another entry already lists
- **THEN** the integrity tests fail and name both entries

### Requirement: One rule covers the executables of its catalog entry
A rule SHALL apply to a program when their normalized names are equal, or when both names belong to the same catalog entry. An equal name SHALL win over a catalog match, whether that rule is enabled or not. Dynamic mode, Priority list mode, the disabled-rule check and the ranking against Claude Code SHALL use the same decision.

#### Scenario: Edge rule added from the picker
- **WHEN** an enabled rule for `msedge.exe` exists and Edge is focused
- **THEN** the rule's text and window-title choice are used in both presence modes

#### Scenario: Renamed executable
- **WHEN** a rule for `teams.exe` is disabled and `ms-teams.exe` is focused
- **THEN** no presence is shown

#### Scenario: App already covered in the picker
- **WHEN** a rule for `teams.exe` exists and `ms-teams.exe` is running
- **THEN** the picker marks Microsoft Teams as added and does not offer a second rule

#### Scenario: Exact rule wins
- **WHEN** an enabled rule for `powershell.exe` and a disabled rule for `pwsh.exe` exist and `pwsh.exe` is focused
- **THEN** no presence is shown

#### Scenario: Browser fork is not captured
- **WHEN** an enabled rule for `chrome.exe` exists and Helium, which runs as `chrome.exe`, is focused
- **THEN** the Chrome rule is not applied

#### Scenario: Tor Browser is not captured by a Firefox rule
- **WHEN** an enabled rule for `firefox` exists and Tor Browser, whose process and window class on Linux also say `firefox`, is focused
- **THEN** the Firefox rule is not applied and no presence is shown

#### Scenario: Disabled rule for the fork
- **WHEN** a rule for `helium` is disabled, a rule for `chrome.exe` is enabled and Helium is focused
- **THEN** no presence is shown

#### Scenario: Private window with a rule that matches through the catalog
- **WHEN** an enabled rule for `msedge.exe` exists and an Edge InPrivate window is focused
- **THEN** the presence shows the rule's text without any window-title text

#### Scenario: Focused program of the selected rule
- **WHEN** Priority list mode selects the rule for `vim.exe` and `gvim.exe` is focused
- **THEN** the presence uses the focused window's title and is not flagged as prioritized over it

#### Scenario: Reserved Claude Code entry
- **WHEN** a process named `claude_code` or `claude-code` runs without a Claude Code session
- **THEN** the reserved Claude Code rule does not match it

### Requirement: Programs outside the catalog keep their own name
A program that matches no catalog entry SHALL be shown under its own process name without `.exe`, for any Unicode name, and SHALL NOT borrow another entry's name, icon or category.

#### Scenario: Process named like a web app
- **WHEN** a program named `make` runs and the catalog entry `make` has no executables
- **THEN** the picker and the rule card treat it as a program outside the catalog

#### Scenario: Short non-ASCII process name
- **WHEN** a program named `文字` that is not in the catalog is focused
- **THEN** the presence shows `文字` and the engine keeps running

### Requirement: Wrong catalog names saved by the picker are repaired
When rules are loaded, a rule for `chrome` named "Looker Studio (web)" or for `excel` named "Excel (Data Analysis)" whose text is still the default SHALL get the correct app name. Any other rule SHALL be left as it is.

#### Scenario: Untouched rule
- **WHEN** a saved `chrome.exe` rule is named "Looker Studio (web)" and has the default text
- **THEN** it loads as "Google Chrome" with the default text for that name

#### Scenario: Edited rule
- **WHEN** the same rule has custom text
- **THEN** the rule is unchanged

