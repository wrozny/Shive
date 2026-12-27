## ADDED Requirements

### Requirement: Worktree of a task
The board SHALL keep for every task the checkout in which an agent took it up last, as the full path of its top folder. It SHALL stay when the task is finished, sent back or archived and when the checkout is removed. The next start SHALL replace it, also when the new place is unknown.

#### Scenario: Removed worktree
- **WHEN** a finished task was worked on in a worktree that no longer exists
- **THEN** the board still tells which one it was

#### Scenario: Taken up again
- **WHEN** a task is started again and the new agent does not tell where it works
- **THEN** the earlier worktree is no longer shown
