## ADDED Requirements

### Requirement: Shortening the lists of projects
Every project in a list, except the open one, SHALL offer to leave the lists. That SHALL change nothing else, and opening the folder of the project SHALL bring it back.

#### Scenario: Taken off the list
- **WHEN** the owner presses the *x* of a project
- **THEN** it is in none of the lists, also after a restart, while agents still find its tasks, and *Undo* brings it back

## MODIFIED Requirements

### Requirement: Projects
The owner SHALL be able to open a project from a folder, close the open one, and return to any other. Without an open project the window SHALL list all projects, most recently used first, with their folders. The project menu SHALL offer the ten used last in a list that opens beside it and, when there are more, lead to the list of all of them. Closing a project SHALL NOT change it; removing one SHALL be reversible.

#### Scenario: Closing and reopening
- **WHEN** the owner chooses *Close project* and then clicks the project in the list
- **THEN** its board is shown again, unchanged

#### Scenario: Agent works while no project is open
- **WHEN** the owner closed a project and an agent adds another one
- **THEN** it appears in the list and the start screen stays

#### Scenario: Removing from the list
- **WHEN** the owner removes the open project in the project menu and chooses *Undo*
- **THEN** the project is back with all its tasks

#### Scenario: More than ten projects
- **WHEN** the owner has twelve projects and chooses *Recent projects* in the project menu
- **THEN** the ten used last are offered, and *More projects…* opens the list with all twelve
