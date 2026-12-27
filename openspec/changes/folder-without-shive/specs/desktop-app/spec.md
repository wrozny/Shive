## ADDED Requirements

### Requirement: Message about files that cannot be understood
The window SHALL say once which file of `.shive` it cannot read and why.

#### Scenario: Conflict
- **WHEN** a task file has the marks of a Git conflict
- **THEN** a message names the file and the conflict
