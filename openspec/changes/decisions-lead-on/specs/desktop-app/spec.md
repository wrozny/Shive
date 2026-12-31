## ADDED Requirements

### Requirement: Going through To review
Accepting or sending back a task in *To review* SHALL open the task below it in that column, in the panel and in the large view, as far as it is shown on the board. After the lowest one it SHALL open the topmost one left. Without any the panel SHALL keep the task and the large view SHALL close. A task that leaves the column with the last answer SHALL stay open, and the large view SHALL offer *Next to review* while there is one. For tasks of other columns a decision SHALL keep the task.

#### Scenario: Beginning in the middle
- **WHEN** three tasks wait in *To review* and the owner accepts the second one in the panel
- **THEN** the third one opens, and after a decision about it the first one

#### Scenario: Last result
- **WHEN** the owner decides about the only task left in *To review*
- **THEN** the panel still shows it, and the large view closes

#### Scenario: Question in between
- **WHEN** the owner answers the last question of a task
- **THEN** the task stays, the answer can be corrected, and in the large view *Next to review* opens the next one

### Requirement: Taking back with Caps Lock
`Ctrl+Z` SHALL take back a decision also while Caps Lock is on.

#### Scenario: Caps Lock is on
- **WHEN** the owner accepts a task and presses `Ctrl+Z` with Caps Lock on
- **THEN** the task is back in *To review* and open
