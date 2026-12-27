## ADDED Requirements

### Requirement: Tasks in the project folder
A project SHALL be able to keep its name, overview, standing notes, areas, digests and tasks also as text files in `.shive` of its main checkout. Every text SHALL come back exactly as it was written. The same state SHALL give the same files, and moving a task SHALL change only `project.md`. Deleted tasks, settings of the window, and paths of worktrees and of the project SHALL NOT be written.

#### Scenario: Another board
- **WHEN** the folder is copied to a computer with an empty board, changed there and copied back
- **THEN** both boards have the same content, including notes, questions, answers, order and archive

#### Scenario: Number that is taken
- **WHEN** another board already has a task with the number of a file
- **THEN** the task gets another number there, and its file keeps its name

### Requirement: Changes on both sides
A change on the board SHALL be written to the folder at once, and a change of a file SHALL be taken over. When both have changed the same part of a task, the file SHALL win and the text of the board SHALL become a note of the task. Several processes MAY do this at the same time.

#### Scenario: Different parts
- **WHEN** a file gets an outcome and the owner adds a note to the same task before it is read
- **THEN** the task has both

#### Scenario: The same part
- **WHEN** the description was changed in the file and on the board
- **THEN** the board shows that of the file, and a note has the other one

### Requirement: Files that disappear
A task whose file is gone SHALL be deleted and SHALL be able to come back with its number. When `project.md` is gone, nothing SHALL be deleted on the board and nothing written to the folder until it is back.

#### Scenario: Another branch
- **WHEN** the owner changes to a branch without `.shive` and back
- **THEN** no task is lost, and the changes made in the meantime are written
