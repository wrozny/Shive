## ADDED Requirements

### Requirement: Ready for agents
Every task in todo that has a title and no open question SHALL be ready for agents, whoever added it and wherever it came from. A task without a title SHALL NOT be listed for agents nor started.

#### Scenario: Sent back
- **WHEN** the owner sends a finished task back
- **THEN** `brief` lists it under *Next* and an agent can start it

#### Scenario: Older board
- **WHEN** a board has tasks that were not handed over
- **THEN** they are ready after the upgrade
