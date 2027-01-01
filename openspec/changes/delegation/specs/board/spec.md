## ADDED Requirements

### Requirement: Who works on a task
The board SHALL keep for every task the name and the process of the agent that took it up last, and when that agent called Shive last. A task in progress SHALL count as left once that process has ended.

#### Scenario: Closed conversation
- **WHEN** the conversation that started a task ends without finishing it
- **THEN** the task stays in progress and counts as left by its agent

### Requirement: Delegated runs
The board SHALL keep what was delegated: program, model, effort, tasks, state and the last words of the agent. A run SHALL go on when the window is closed. Ended runs SHALL be removed after a week.

#### Scenario: Window closed meanwhile
- **WHEN** a delegated agent ends while the window is closed
- **THEN** the next window shows how it ended
