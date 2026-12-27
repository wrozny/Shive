## ADDED Requirements

### Requirement: Option for the project folder
The panel of a project and the dialog for a new one SHALL offer to keep the tasks in the project folder. The option SHALL be off by default and SHALL say who can read the files. Turning it off SHALL remove only files that Shive wrote, and SHALL be reversible. A folder that has these files SHALL be loaded when it is opened, and SHALL turn the option on unless the owner has turned it off.

#### Scenario: Off and Undo
- **WHEN** the owner turns the option off and chooses *Undo*
- **THEN** the files are gone and then back, a file of somebody else in `.shive` is untouched, and the board has not changed

#### Scenario: Folder that disappears
- **WHEN** `.shive` is gone while the project is open
- **THEN** a message says so, and the board stays as it is

#### Scenario: Deleting such a project
- **WHEN** the owner is asked whether to delete a project with this option
- **THEN** the question says that its folder keeps the tasks and brings them back when it is opened
