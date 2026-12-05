# browser-detection Specification

## Purpose
Defines how browsers are identified, including Chromium-based and Firefox-based forks that share a process name, how browser window titles are parsed, and which browser entries and icons the catalog ships.
## Requirements
### Requirement: Disambiguate Chromium-based and Firefox-based browser forks
The system SHALL identify specific browser forks even when their running process shares an upstream executable name (such as `chrome.exe`, `chromium`, `opera.exe`, or `firefox.exe`) by inspecting the window title suffix and executable path.

#### Scenario: Helium Browser running as chrome.exe on Windows
- **WHEN** the active window process is `chrome.exe` with executable path `C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe` and window title `GitHub - Helium`
- **THEN** the engine resolves the app as `helium` (`Helium Browser`) with `helium.png` instead of `Google Chrome`

#### Scenario: Helium Browser with bare or untitled window
- **WHEN** the active window process is `chrome.exe` with executable path `C:\Users\alice\AppData\Local\imput\Helium\Application\chrome.exe` and window title `New Tab`
- **THEN** the engine resolves the app as `helium` (`Helium Browser`) via the executable path

#### Scenario: Opera GX running as opera.exe on Windows
- **WHEN** the active window process is `opera.exe` with executable path `C:\Users\alice\AppData\Local\Programs\Opera GX\opera.exe`
- **THEN** the engine resolves the app as `operagx` (`Opera GX`) with `operagx.png` instead of standard `Opera`

#### Scenario: Tor Browser running as firefox.exe
- **WHEN** the active window process is `firefox.exe` with window title `DuckDuckGo — Tor Browser` or executable path containing `Tor Browser`
- **THEN** the engine resolves the app as `torbrowser` (`Tor Browser`) with `torbrowser.png` instead of `Firefox`

#### Scenario: Non-browser process is never misclassified
- **WHEN** the active window process is `code.exe` with window title `helium.rs - Visual Studio Code`
- **THEN** browser disambiguation returns no override and the process remains `code.exe`

### Requirement: Parse browser window titles across hyphen, em-dash, and en-dash separators
The system SHALL strip the trailing browser name from window titles separated by ` - `, ` — `, or ` – `, and fall back to `"Browsing the web"` when the title is empty, `"New Tab"`, only the browser name, or the window is not classified as `Normal`. For `edge`, whose titles end with `<profile name> - Microsoft Edge`, the profile name SHALL be stripped as well.

#### Scenario: Firefox-family browser with em-dash title
- **WHEN** the active window is `Zen Browser` with title `Rust Documentation — Zen Browser`
- **THEN** the formatted presence state is `Browsing Rust Documentation`

#### Scenario: Edge title with a profile name
- **WHEN** the active window is `Microsoft Edge` with title `Sample Page - Profile 1 - Microsoft Edge`
- **THEN** the formatted presence state is `Browsing Sample Page`

#### Scenario: Private or incognito browser window
- **WHEN** the active window title is `Medical Portal — Mozilla Firefox Private Browsing`, `Portal — Mozilla Firefox — navegação privativa`, `Mail - [InPrivate] - Microsoft Edge`, or `DuckDuckGo — Tor Browser`
- **THEN** `extract_browser_subject` returns `None` and the formatted presence state is `"Browsing the web"`

#### Scenario: Browser whose private state cannot be determined
- **WHEN** the active window is `Brave Browser` with title `Lab results - Patient Portal - Brave`
- **THEN** `extract_browser_subject` returns `None` and the formatted presence state is `"Browsing the web"`

#### Scenario: Bare browser name or New Tab title
- **WHEN** the active window is `Helium Browser` with title `Helium` or `New Tab - Helium`
- **THEN** the formatted presence state is `Browsing the web`

### Requirement: Expanded browser and Filmora catalog entries and icons
The catalog (`apps.json`) SHALL include `helium`, `chromium`, `librewolf`, `operagx`, `torbrowser`, and `safari` with valid `icon_url` entries backed by committed 256×256 PNGs in `public/assets/icons/`, broadened cross-platform executable lists for existing browsers and `wondersharefilmora`, and `scripts/icon-sources.json` SHALL track `helium` and `wondersharefilmora` under `keep` so `npm run assets:generate` passes with zero unmapped icons.

#### Scenario: Catalog lookup for newly added browsers
- **WHEN** `AppRegistry::find_app` is queried with `helium.exe`, `chromium`, `librewolf.exe`, `operagx`, `torbrowser`, `safari`, or `wondershare filmora.exe`
- **THEN** it returns the matching catalog entry with its dedicated `icon_url`

### Requirement: Private browser windows are identified per browser and fail closed
The system SHALL classify every browser window as `Normal`, `Private` or `Unknown` from the resolved browser id and the window title, and SHALL treat only `Normal` as safe for publishing a page title. Zero-width characters SHALL be ignored and comparisons SHALL be case-insensitive.

- Firefox-family browsers (`firefox`, `librewolf`, `zen`): `Normal` only when the text after the last title separator is exactly the browser's own name (`Mozilla Firefox`, `Firefox Developer Edition`, `Firefox Nightly`, `LibreWolf`, `Zen Browser`). When the browser's name appears in the title but is not exactly the last segment, the window is `Private`. Otherwise it is `Unknown`.
- `edge`: `Private` when the title contains `InPrivate` or `[Guest]`; `Normal` when the text after the last separator is `Microsoft Edge`; otherwise `Unknown`.
- `torbrowser`: always `Private`.
- Every other browser id, including `chrome`, `chromium`, `brave`, `vivaldi`, `opera`, `operagx`, `helium`, `arc`, `safari` and ids the system does not know: `Unknown`, because these browsers title a private window like a normal one.
- For any browser, a title that carries a known private marker (`Private Browsing`, `(Incognito)`, `[InPrivate]`, `Private Window`) is `Private`.

#### Scenario: Firefox private window in English
- **WHEN** the browser is `firefox` and the window title is `Medical Portal — Mozilla Firefox Private Browsing`
- **THEN** the window is `Private`

#### Scenario: Firefox private window in another language
- **WHEN** the browser is `firefox` and the window title is `Portal — Mozilla Firefox — navegação privativa`
- **THEN** the window is `Private`, because `Mozilla Firefox` is not the last segment

#### Scenario: Firefox normal window
- **WHEN** the browser is `firefox` and the window title is `GitHub — Mozilla Firefox`
- **THEN** the window is `Normal`

#### Scenario: Edge InPrivate window
- **WHEN** the browser is `edge` and the window title is `Mail - [InPrivate] - Microsoft Edge`, with or without a zero-width space inside `Microsoft Edge`
- **THEN** the window is `Private`

#### Scenario: Edge Guest window
- **WHEN** the browser is `edge` and the window title is `Mail - [Guest] - Microsoft Edge`
- **THEN** the window is `Private`

#### Scenario: Edge normal window
- **WHEN** the browser is `edge` and the window title is `Docs - Profile 1 - Microsoft Edge`
- **THEN** the window is `Normal`

#### Scenario: Browser that titles private windows like normal ones
- **WHEN** the browser is `chrome`, `chromium`, `brave`, `vivaldi`, `opera`, `operagx`, `helium`, `arc` or `safari` and the window title is `Lab results - Patient Portal - Brave` or `Admin - Google Chrome`
- **THEN** the window is `Unknown`

#### Scenario: Browser the system does not know
- **WHEN** the resolved browser id has no classification rule
- **THEN** the window is `Unknown`

#### Scenario: Firefox window without the browser name
- **WHEN** the browser is `firefox` and the window title is `Library`
- **THEN** the window is `Unknown`

