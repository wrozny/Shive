## ADDED Requirements

### Requirement: Priority
A task SHALL be urgent, normal or for whenever, normal by default. The priority SHALL NOT change its place in a column, and moving a task SHALL NOT change its priority. A new task SHALL go to the end of todo, one that comes back to its top.

#### Scenario: Whenever on top
- **WHEN** a task for whenever is put before an urgent one
- **THEN** it stays there and is still for whenever

#### Scenario: Older board
- **WHEN** a board that was sorted by priority is upgraded
- **THEN** its tasks keep the order in which they were shown
