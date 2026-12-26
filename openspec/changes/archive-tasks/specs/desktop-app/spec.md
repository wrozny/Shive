## ADDED Requirements

### Requirement: Archived tasks
The board SHALL NOT show archived tasks. The project menu SHALL open a list of them, the latest first, from which each can be opened in the panel and brought back to *Done*. Archiving SHALL be reversible with *Undo*.

#### Scenario: Looking something up
- **WHEN** the owner chooses a task in the list of archived tasks
- **THEN** the panel shows it with its outcome and offers to bring it back

#### Scenario: Brought back
- **WHEN** the owner brings an archived task back
- **THEN** it is in *Done* and stays there for another 24 hours
