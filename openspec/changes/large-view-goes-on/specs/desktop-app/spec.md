## ADDED Requirements

### Requirement: Going through To review
In the large view, accepting or sending back a task in *To review* SHALL open the topmost task left in that column, as far as it is shown on the board. Without one the dialog SHALL close. A task that leaves the column with the last answer SHALL stay open and SHALL offer *Next to review* while there is one. In the panel and for tasks of other columns a decision SHALL keep the task.

#### Scenario: Several results
- **WHEN** three tasks wait in *To review* and the owner accepts or sends back each one in the large view
- **THEN** the next one opens after each decision, and the board is back after the last

#### Scenario: Question in between
- **WHEN** the owner answers the last question of a task
- **THEN** the task stays, the answer can be corrected, and *Next to review* opens the next one

### Requirement: Adding tasks in the large view
The large view of a task in *To do* SHALL offer *Add next task*, and `Ctrl+N` SHALL do the same. The dialog SHALL stay open with the new empty task and the cursor in its title. A text that is being typed SHALL be saved first, also when `Ctrl+N` is pressed in the panel.

#### Scenario: Series of tasks
- **WHEN** the owner types a title and chooses *Add next task* without pressing Enter
- **THEN** the first task is on the board with its title, and the next title can be typed at once
