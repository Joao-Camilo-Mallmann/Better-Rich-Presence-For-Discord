## ADDED Requirements

### Requirement: Trusted system binary resolution on Linux
Linux window and idle backends SHALL resolve helper executables (`busctl`, `xprop`, `hyprctl`, `swaymsg`, `xprintidle`) exclusively from root-owned, non-group/world-writable system binary directories (`/usr/bin`, `/bin`, `/usr/local/bin`, `/run/current-system/sw/bin`) instead of searching user-writable `PATH` entries.

#### Scenario: Rejecting path traversal or untrusted PATH binaries
- **WHEN** `resolve_trusted_command` is called with a relative path containing `/` or a binary present only in a user-writable `PATH` directory
- **THEN** it returns `None` and refuses to execute it

### Requirement: Current-user and start-time validated Linux process scanning
`ProcessScanner` on Linux SHALL inspect only `/proc/<pid>` entries owned by the current user's UID and SHALL key cached process names by `(pid, starttime)` from `/proc/<pid>/stat` so PID reuse cannot return stale process names.

#### Scenario: Other users' processes are ignored and PID reuse invalidates cache
- **WHEN** `ProcessScanner::scan` inspects `/proc`
- **THEN** processes owned by other UIDs are skipped
- **AND** a reused PID with a different `starttime` refreshes its executable name
