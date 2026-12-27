## ADDED Requirements

### Requirement: Folder for agents without Shive
Shive SHALL write `.shive/README.md`, which tells an agent that has only the files how to work with them. A task file with any name SHALL become a task and SHALL be renamed to its number. Missing fields, another order of fields, other line ends and forgotten marks SHALL NOT keep a file from being read, and unknown fields SHALL stay.

#### Scenario: Agent with files only
- **WHEN** an agent writes an outcome under `## Outcome` without the mark and adds `tasks/new-idea.md` with a heading and a text
- **THEN** the outcome and a new task are on the board, and the new file is named after its number

### Requirement: Rules for files
A task that a file calls done SHALL go to *To review*, unless it was there or accepted on this board before. A task that a file wants to have reviewed SHALL stay in progress while it has neither an outcome nor an open question. The first loading of a project SHALL take the states as they are.

#### Scenario: Accepted by an agent
- **WHEN** a file changes from to do to done, with an outcome
- **THEN** the task waits for the owner in *To review*, and the file says so

#### Scenario: No outcome
- **WHEN** a file changes to review without an outcome
- **THEN** the task is in progress

### Requirement: Files that cannot be understood
A file with a Git conflict or without readable text SHALL be left as it is, and the board SHALL keep the last good state of what it describes. It SHALL be read by itself once it is repaired.

#### Scenario: Conflict
- **WHEN** a task file has the marks of a Git conflict and is repaired later
- **THEN** the task does not change until then, and afterwards it has the repaired content
