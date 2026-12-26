## ADDED Requirements

### Requirement: Areas
A project SHALL keep every area that a task or a digest has had, and those the owner has added, until the owner removes them. Renaming an area SHALL change its tasks and its digest with it and SHALL be refused when the name is taken. Only an area without tasks and digest SHALL be removable.

#### Scenario: Last task leaves
- **WHEN** the only task of an area moves to another one
- **THEN** the area can still be chosen

#### Scenario: Renamed
- **WHEN** the owner renames an area with finished tasks and a digest
- **THEN** `brief` with the new name shows that digest, and its tasks still count as covered
