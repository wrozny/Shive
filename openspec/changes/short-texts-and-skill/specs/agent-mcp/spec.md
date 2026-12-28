## ADDED Requirements

### Requirement: Short descriptions
Agents SHALL be told to write short. A description of more than 1 000 characters in `add_tasks` or `update_task` SHALL be refused with the limit and change nothing, unless the text it replaces was as long.

#### Scenario: Wall of text
- **WHEN** an agent adds two tasks and one description is too long
- **THEN** none is added, and the answer says what to keep
