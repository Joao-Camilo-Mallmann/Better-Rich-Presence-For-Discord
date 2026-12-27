## MODIFIED Requirements

### Requirement: App picker
The app picker SHALL list running and installed apps that can be added, show running apps without waiting for installed ones, mark apps that are running and apps that are already configured, and close when the user presses Escape or clicks outside it. It SHALL offer a search by app name or process name and the filters "All", "Running" and "Installed", with "All" selected first. An app counts as configured when an existing rule already covers it.

#### Scenario: Close with Escape
- **WHEN** the picker is open and the user presses Escape
- **THEN** the picker closes without adding an app

#### Scenario: Add an app that is not running
- **WHEN** the user searches for an installed app that is not running and selects it
- **THEN** a rule with its executable name and default text is added to the end of the list

#### Scenario: Installed apps still loading
- **WHEN** the picker opens and installed apps are not ready
- **THEN** the running apps can already be searched and added, and the picker says it is still looking

#### Scenario: Filter
- **WHEN** the user selects "Running"
- **THEN** only running apps that match the search are listed

#### Scenario: App covered by another executable
- **WHEN** a rule for `teams.exe` exists and `ms-teams.exe` is installed
- **THEN** Microsoft Teams is marked as added
