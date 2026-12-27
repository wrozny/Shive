## ADDED Requirements

### Requirement: Deleting a project
Only the tab *Danger* of the settings SHALL offer to delete a project with its data. It SHALL list all projects. A dialog inside the window SHALL ask first, SHALL say what is deleted and that the folder stays, and SHALL accept the confirmation only after five seconds. Afterwards *Undo* SHALL be offered.

#### Scenario: Confirmed
- **WHEN** the owner presses *Delete…*, waits and presses *Confirm*
- **THEN** the project is gone, and *Undo* brings it back with all its tasks

#### Scenario: Too early
- **WHEN** the owner presses *Confirm* before the five seconds are over
- **THEN** nothing happens and the question stays

#### Scenario: Cancelled
- **WHEN** the owner presses *Cancel*
- **THEN** the settings are shown again and nothing has changed

### Requirement: Leaving the lists is harmless
The *x* of a project and the message after it SHALL say that its tasks stay.

#### Scenario: Start screen
- **WHEN** the owner presses the *x* of a project on the start screen
- **THEN** the message says that the project is off the list and its tasks stay
