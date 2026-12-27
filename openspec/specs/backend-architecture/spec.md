# backend-architecture Specification

## Purpose
Defines the layers of the Rust backend, what each may depend on, and what is tested without Tauri, Discord or a desktop session.
## Requirements
### Requirement: Dependencies point inward
Code in `src-tauri/src/domain/` SHALL depend only on `std` and `serde`. Code in `src-tauri/src/application/` SHALL NOT import Tauri, Win32, HTTP, Discord or file-system APIs, nor the `infrastructure` and `interface` modules. An automated test SHALL enforce both rules.

#### Scenario: Forbidden import
- **WHEN** a file in `src-tauri/src/application/` imports `tauri`
- **THEN** `cargo test` fails and names the file and the import

### Requirement: Core logic is testable alone
The presence engine, the window watcher and the rule edits SHALL be testable with `cargo test` without Tauri, Discord, a network connection or a desktop session.

#### Scenario: Rule edit
- **WHEN** a test adds, updates, reorders and deletes rules with an in-memory store
- **THEN** it can check both the resulting list and what was saved

#### Scenario: Watcher
- **WHEN** a test feeds the watcher a scripted sequence of windows and idle times
- **THEN** it can check the events the engine would receive

### Requirement: The Discord transport is contained
Connecting to Discord, finding its pipe, retrying, reconnecting and switching the application id SHALL be implemented in one infrastructure module that does not depend on Tauri or on the application state.

#### Scenario: The transport is replaced
- **WHEN** the library that talks to Discord is replaced
- **THEN** no file in `domain/`, `application/` or `interface/` has to change

### Requirement: The frontend contract is stable
Tauri command names, arguments, payloads and event names SHALL change only through an OpenSpec change that names them.

#### Scenario: The frontend calls a command
- **WHEN** a command name used in `src/` is not registered in the backend
- **THEN** `cargo test` fails and names the command

