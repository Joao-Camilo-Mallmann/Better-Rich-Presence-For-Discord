## ADDED Requirements

### Requirement: A request without an answer does not stop the connection
Waiting for Discord to confirm an activity SHALL end after a few seconds. A refused or unanswered activity SHALL NOT keep later activities, or a clear, from being sent. Text of one character SHALL be made longer, and an image link that is too long for Discord SHALL be left out, because Discord refuses an activity that has them.

#### Scenario: Discord refuses an activity
- **WHEN** Discord answers an activity with an error and the user then opens a hidden app
- **THEN** the activity is cleared on Discord

#### Scenario: Idle message of one character
- **WHEN** the idle message is a single character such as an emoji
- **THEN** Discord accepts the activity
