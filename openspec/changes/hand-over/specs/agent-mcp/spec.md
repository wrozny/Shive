## ADDED Requirements

### Requirement: Tasks that are with the owner
`brief` and `search` SHALL leave out tasks that are not handed over. Starting one SHALL be refused with the reason.

#### Scenario: Still being written
- **WHEN** the owner has given a new task a title and a description, but has not handed it over
- **THEN** no agent sees it under *Next*, and `start_task` says that the owner has to hand it over first
