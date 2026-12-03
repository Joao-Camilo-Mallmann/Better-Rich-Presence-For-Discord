## ADDED Requirements

### Requirement: Control-character sanitization for untrusted log text
The backend logger SHALL strip all ASCII and Unicode control characters (including ESC `\x1b`, BEL `\x07`, and C1 controls) from log message text before formatting terminal output or emitting `"app-log"` events, preventing terminal escape/OSC injection from untrusted window titles or hook payloads.

#### Scenario: Window title containing ANSI or OSC escape sequences
- **WHEN** a log record contains `\x1b]52;c;...\x07` or `\x1b[31m` in its message
- **THEN** `sanitize_log_text` and `truncate_for_log` strip those control sequences while preserving readable text
- **AND** `format_terminal_line` only emits its own trusted ANSI color sequences when color is enabled
