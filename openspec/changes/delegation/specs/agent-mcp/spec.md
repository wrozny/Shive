## ADDED Requirements

### Requirement: Recording who works
`start_task` SHALL record the client and its process. `update_task` with a `worktree` SHALL record them anew for a task in progress, so that a resumed conversation is known again. Reading or correcting a task SHALL NOT change who works on it. `brief` SHALL mark a task in progress whose conversation has ended.

#### Scenario: Another agent reads
- **WHEN** an agent reads a task that another one has started
- **THEN** the other one is still recorded
