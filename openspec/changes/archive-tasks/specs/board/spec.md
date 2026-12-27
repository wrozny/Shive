## ADDED Requirements

### Requirement: Archive
A task in done SHALL be archived when the owner asks for it, and by itself after 24 hours in that state while the window is open or when it opens next. Archiving SHALL NOT change what agents see. A task that leaves done SHALL leave the archive.

#### Scenario: A day later
- **WHEN** a task has been in done for 24 hours
- **THEN** it is archived without any action

#### Scenario: Outcome without a digest
- **WHEN** an archived task is not covered by a digest
- **THEN** `brief` still lists its outcome
