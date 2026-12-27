## MODIFIED Requirements

### Requirement: Running process list on Linux
On Linux the running-process list offered to the user SHALL contain only the current user's processes that have an executable, named by executable file name, excluding kernel threads, the app itself, and common desktop daemons. A browser that runs under another browser's executable name SHALL be named by its own catalog id, found from its executable path.

#### Scenario: Kernel threads hidden
- **WHEN** the user opens the process picker on Linux
- **THEN** kernel threads such as `kworker/0:1` and other users' processes are not listed

#### Scenario: User application listed
- **WHEN** Firefox is running for the current user
- **THEN** the picker lists `firefox`

#### Scenario: Browser fork
- **WHEN** a browser from the catalog runs from its own install folder under the executable name `chrome`
- **THEN** the picker lists it under its own name and not as Google Chrome
