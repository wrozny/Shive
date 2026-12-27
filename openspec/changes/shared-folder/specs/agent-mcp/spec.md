## ADDED Requirements

### Requirement: Tasks from the project folder
Each tool SHALL work with the current files of `.shive` and SHALL write its result to them. A project that is not on the board but brings `.shive` along SHALL be added by the first call, also by one that only reads.

#### Scenario: First call on another computer
- **WHEN** an agent calls `brief` in a folder with `.shive` that this board does not know
- **THEN** the answer has the tasks, notes and digests of the folder
