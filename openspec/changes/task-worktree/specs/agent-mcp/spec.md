## ADDED Requirements

### Requirement: Telling the worktree
`start_task` and `update_task` SHALL accept any folder of the checkout the agent works in. Without it `start_task` SHALL record the folder of the server only if that is a linked worktree of the project, and SHALL otherwise ask for it in its answer. It SHALL never assume the main checkout. A folder that does not exist, is not a full path or belongs to another project SHALL be refused, and the task SHALL stay as it was.

#### Scenario: Server in the main checkout
- **WHEN** an agent starts a task without naming its worktree and its server runs in the main checkout
- **THEN** no worktree is recorded, and the answer says how to name it later

#### Scenario: Server in a linked worktree
- **WHEN** an agent starts a task without naming its worktree and its server runs in a linked worktree of the project
- **THEN** that worktree is recorded

#### Scenario: Folder of another project
- **WHEN** an agent starts a task with a folder of another project
- **THEN** the call is refused with a hint, and the task is still in the queue
