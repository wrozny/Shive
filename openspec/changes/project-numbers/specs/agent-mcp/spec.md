## ADDED Requirements

### Requirement: Numbers belong to a project
A task number in a call SHALL mean the task of the project given by `project`, or of the working folder without it. In a folder that is not on the board the refusal SHALL ask for `project`.

#### Scenario: Same number twice
- **WHEN** two projects have a task #1 and an agent starts #1 in the folder of one of them
- **THEN** only the task of that project is started
