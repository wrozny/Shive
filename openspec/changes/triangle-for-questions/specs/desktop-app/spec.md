## ADDED Requirements

### Requirement: Waiting for an answer
A card SHALL carry a red triangle while a question of an agent is open, and only then.

#### Scenario: Agent asks
- **WHEN** an agent asks a question about a task
- **THEN** its card moves to *To review* and carries the triangle

#### Scenario: Agent finishes
- **WHEN** an agent finishes a task without a question
- **THEN** its card moves to *To review* without the triangle
