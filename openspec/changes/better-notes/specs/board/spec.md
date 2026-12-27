## ADDED Requirements

### Requirement: Order of notes
Notes SHALL have an order that the owner can change, and agents SHALL receive them in it. A new note SHALL come last. A restored note SHALL be back in its place.

#### Scenario: Most important first
- **WHEN** the owner moves the last note of a task to the top
- **THEN** `get_task` lists it first
