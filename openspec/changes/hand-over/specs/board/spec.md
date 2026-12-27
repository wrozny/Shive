## ADDED Requirements

### Requirement: Handing over
A task that the owner adds SHALL stay with the owner until it is handed over, and so SHALL a task that moves from review or done to todo. A task without a title SHALL NOT be handed over. Tasks added by agents and tasks that an agent gives back SHALL count as handed over.

#### Scenario: Sent back
- **WHEN** the owner sends a finished task back and has not handed it over
- **THEN** it cannot be started, and once it is handed over it can

#### Scenario: Older board
- **WHEN** a board of an older version is upgraded
- **THEN** all its tasks with a title count as handed over
