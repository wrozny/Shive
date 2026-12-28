## ADDED Requirements

### Requirement: One folder dialog
The window SHALL have at most one folder dialog of Windows open. The dialog SHALL belong to the window, and the window SHALL take no input until the dialog is closed.

#### Scenario: Several clicks
- **WHEN** the owner clicks *Change…* several times in a row
- **THEN** one folder dialog opens, in front of the window

#### Scenario: Again after it was closed
- **WHEN** the owner cancels the dialog and clicks *Change…* again
- **THEN** the dialog opens again
