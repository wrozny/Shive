## ADDED Requirements

### Requirement: Already worked on
A card in *To do* SHALL carry a yellow triangle when its task was sent back or its questions were answered, until an agent starts it, whether or not it is handed over.

#### Scenario: Sent back
- **WHEN** the owner presses *Send back*
- **THEN** the card in *To do* carries the yellow triangle at once, beside the pencil

#### Scenario: Started again
- **WHEN** an agent starts the task
- **THEN** the triangle is gone
