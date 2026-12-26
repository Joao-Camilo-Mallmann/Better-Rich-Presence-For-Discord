## MODIFIED Requirements

### Requirement: Terminal, remote-access, mail, chat and security apps never publish title text
The catalog SHALL place terminal emulators and shells in the category `terminal`, SSH, file-transfer and remote-desktop clients in `remote`, mail clients in `mail`, and game stores and launchers in `gaming`. Apps in the categories `terminal`, `remote`, `mail`, `communication`, `gaming` and `security` SHALL never publish window-title text, in a generated presence or through a rule placeholder, whatever `share_window_titles` is. The generic activities SHALL be `Using the terminal` for `terminal`, `Working on a remote machine` for `remote` `Checking email` for `mail` and `Browsing games` for `gaming`. `database` and `data` catalog apps and apps not in the catalog SHALL keep their generic activity in generated presences.

#### Scenario: Terminal window
- **WHEN** `share_window_titles` is `true` and the foreground app is `Windows Terminal` with window title `user@devbox: ~/projects/demo`
- **THEN** `details` is `Windows Terminal` and `state` is `Using the terminal`

#### Scenario: Remote-access client
- **WHEN** `share_window_titles` is `true` and the foreground app is `FileZilla` with window title `sftp://deploy@203.0.113.7 - FileZilla`
- **THEN** `state` is `Working on a remote machine`

#### Scenario: Mail client
- **WHEN** `share_window_titles` is `true` and the foreground app is `Microsoft Outlook` with window title `Inbox - user@example.com - Outlook`
- **THEN** `state` is `Checking email`

#### Scenario: Rule for a terminal with a title placeholder
- **WHEN** an enabled rule for `windowsterminal.exe` has state `{title}` and the window title is `user@devbox: ~/projects/demo`
- **THEN** `{title}` renders as empty text

#### Scenario: Game launcher
- **WHEN** `share_window_titles` is `true` and the foreground app is `Steam`, whose chat window has a friend's name as its title
- **THEN** `details` is `Steam` and `state` is `Browsing games`

#### Scenario: Rule for a game launcher with a title placeholder
- **WHEN** an enabled rule for `steam.exe` has state `{title}`
- **THEN** `{title}` renders as empty text
