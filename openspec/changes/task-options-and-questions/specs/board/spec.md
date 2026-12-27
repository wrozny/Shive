## ADDED Requirements

### Requirement: Priority
A task SHALL have a high, normal or low priority, normal by default. Tasks in todo SHALL be ordered by priority and within it by position. A task that is put between others SHALL take the nearest priority that keeps this order. A task that comes back to todo SHALL go to the top of its priority, any other one to the end of it.

#### Scenario: Low task put on top
- **WHEN** a low task is put before a high one
- **THEN** it stays there and has a high priority

### Requirement: Questions
An agent SHALL be able to hand a task to the owner with a proposal and one to four questions, each with two to four options. The proposal SHALL become an agent note, and the task SHALL move to review. Until every question is answered, the task SHALL NOT be started, finished or covered by a digest. The last answer SHALL move a task in review back to todo.

#### Scenario: Answered
- **WHEN** the owner answers the last open question
- **THEN** the task is in todo, at the top of its priority, and can be started once it is handed over

#### Scenario: Moved without an answer
- **WHEN** the owner moves a task with an open question to todo
- **THEN** starting it is refused until the question is answered

### Requirement: Doubt
A task the owner is not sure about SHALL NOT be finished. Asking the owner SHALL clear the mark.

#### Scenario: Built without asking
- **WHEN** an agent finishes a task that still has the mark
- **THEN** the call is refused and names `ask_owner`
