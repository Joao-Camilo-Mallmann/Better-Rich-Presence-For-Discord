## MODIFIED Requirements

### Requirement: Parse browser window titles across hyphen, em-dash, and en-dash separators
The system SHALL strip the trailing browser name from window titles separated by ` - `, ` — `, or ` – `, and fall back to `"Browsing the web"` when the title is empty, `"New Tab"`, only the browser name, or indicates a private/incognito/Tor browsing window.

#### Scenario: Firefox-family browser with em-dash title
- **WHEN** the active window is `Zen Browser` with title `Rust Documentation — Zen Browser`
- **THEN** the formatted presence state is `Browsing Rust Documentation`

#### Scenario: Private or incognito browser window
- **WHEN** the active window title indicates private browsing (e.g. `Medical Portal — Mozilla Firefox Private Browsing`, `Admin - Google Chrome (Incognito)`, `Mail - [InPrivate] - Microsoft Edge`, or `DuckDuckGo — Tor Browser`)
- **THEN** `extract_browser_subject` returns `None` and the formatted presence state is `"Browsing the web"`

#### Scenario: Bare browser name or New Tab title
- **WHEN** the active window is `Helium Browser` with title `Helium` or `New Tab - Helium`
- **THEN** the formatted presence state is `Browsing the web`
