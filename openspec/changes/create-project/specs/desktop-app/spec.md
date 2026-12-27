## ADDED Requirements

### Requirement: Creating a project
The owner SHALL be able to create a project from the project menu and from the start screen by its name and place. The dialog SHALL suggest the folder in which the last project lies, or *Documents*, and SHALL show the folder that will be made. Shive SHALL make this folder with nothing in it and open the project. A folder that exists SHALL be opened as it is, and a message SHALL say so.

#### Scenario: New folder
- **WHEN** the owner types a name and presses Enter
- **THEN** the folder is in the shown place, it is empty, and its board is open

#### Scenario: Folder that exists
- **WHEN** the folder is there already
- **THEN** its board is open, nothing in the folder has changed, and a message says that it was there

### Requirement: Folders that cannot be created
Shive SHALL refuse a name that Windows forbids, a place that cannot be reached, a place that belongs to another project, and a folder of Windows or of a program. A message SHALL give the reason in the language of the owner. Nothing SHALL be made, and the dialog SHALL keep what was typed.

#### Scenario: Inside another project
- **WHEN** the place lies in a Git repository
- **THEN** the message names the project it belongs to, and no folder is made

#### Scenario: Forbidden name
- **WHEN** the name is `CON` or ends with a dot
- **THEN** a message says that Windows does not allow it, and the name is still in the field
