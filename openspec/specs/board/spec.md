# Board

## Purpose

The data every part of Shive shares: projects, tasks, notes and digests in one file, and the rules for changing them.

## Requirements

### Requirement: One local board
Shive SHALL keep everything in `%USERPROFILE%\.shive\shive.db`, or in the folder named by `SHIVE_HOME`. The window and any number of MCP servers SHALL be able to use it at the same time.

#### Scenario: Several agents write at once
- **WHEN** several processes change the board at the same moment
- **THEN** every change is either applied completely or refused with a reason

### Requirement: Project identity
A project SHALL be identified by the main checkout of the Git repository that contains the working folder, or by the folder itself outside Git. System folders and folders above the user profile SHALL NOT become projects.

#### Scenario: Linked worktree
- **WHEN** an agent works in a linked worktree or a subfolder of a repository
- **THEN** it uses the same project as an agent in the main checkout

### Requirement: Life of a task
A task SHALL be in exactly one of the states todo, doing, review and done. Finishing a task SHALL require a summary and move it to review. Only the owner SHALL move a task to done or back from review.

#### Scenario: Finishing without a summary
- **WHEN** an agent finishes a task with an empty summary
- **THEN** the call is refused and the task keeps its state

#### Scenario: Sent back
- **WHEN** the owner moves a finished task back to todo
- **THEN** the task keeps its last outcome and counts as returned

### Requirement: Digests cover named tasks
A digest SHALL cover exactly the finished tasks named when it is written. A task that is reopened, finished again or moved to another area SHALL no longer count as covered.

#### Scenario: Task finished in the meantime
- **WHEN** a task is finished while another agent writes the digest of its area
- **THEN** its outcome stays visible until a later digest names it

### Requirement: Reversible deletion
Deleted tasks, notes and projects SHALL disappear at once, SHALL be restorable, and SHALL be removed for good after seven days.

#### Scenario: Undo
- **WHEN** the owner undoes a deletion
- **THEN** the task is back with its description, notes and position

### Requirement: Open to newer versions
Shive SHALL keep working on a board that a newer version has upgraded, ignoring what it does not know.

#### Scenario: Unknown state
- **WHEN** a task has a state this version does not know
- **THEN** it is shown as todo
