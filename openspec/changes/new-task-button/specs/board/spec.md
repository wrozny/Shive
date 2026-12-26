## ADDED Requirements

### Requirement: Drafts
A task without a title SHALL be a draft of the owner. `brief` and `search` SHALL NOT show it to agents, and it SHALL NOT be started. A draft without description and notes SHALL be removed when the owner leaves it.

#### Scenario: Title follows later
- **WHEN** the owner adds a task and has not given it a title yet
- **THEN** agents do not see it, and once it has a title it is one of the next tasks

#### Scenario: Nothing written
- **WHEN** the owner adds a task and closes it without writing anything
- **THEN** it is gone
