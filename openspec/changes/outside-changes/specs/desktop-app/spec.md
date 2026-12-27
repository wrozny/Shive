## ADDED Requirements

### Requirement: Changes from the project folder
A card that was added or changed through the files of `.shive` SHALL have a mark until the owner opens the task, also after a restart. The window SHALL tell once for each loading how many tasks wait for review, are new and have changed otherwise. Changes made in the window or over MCP, and the first loading of a project, SHALL cause neither.

#### Scenario: Window was closed
- **WHEN** files change while the window is closed, whether or not an agent reads them first
- **THEN** the next start shows the marks and one message

#### Scenario: Opened
- **WHEN** the owner opens a marked task
- **THEN** its mark is gone and stays gone
