## ADDED Requirements

### Requirement: First start of several processes
Processes that open a board which does not exist yet at the same moment SHALL all succeed and SHALL share one board.

#### Scenario: Six agents on a new computer
- **WHEN** six agents make their first call at the same time
- **THEN** all calls succeed and the board has the tasks of all six
