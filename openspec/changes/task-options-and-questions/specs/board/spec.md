## ADDED Requirements

### Requirement: Questions
An agent SHALL be able to hand a task to the owner with a proposal and one to four questions, each with two to four options. The proposal SHALL become an agent note, and the task SHALL move to review. Until every question is answered, the task SHALL NOT be started, finished or covered by a digest. The last answer SHALL move a task in review back to todo.

#### Scenario: Answered
- **WHEN** the owner answers the last open question
- **THEN** the task is in todo, at its top, and can be started once it is handed over

#### Scenario: Moved without an answer
- **WHEN** the owner moves a task with an open question to todo
- **THEN** starting it is refused until the question is answered

### Requirement: Doubt
A task the owner is not sure about SHALL NOT be finished. Asking the owner SHALL clear the mark.

#### Scenario: Built without asking
- **WHEN** an agent finishes a task that still has the mark
- **THEN** the call is refused and names `ask_owner`
