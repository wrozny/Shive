## ADDED Requirements

### Requirement: Sorting a column
The name of a column with cards SHALL open a menu with *Sort* on a left click and by keyboard. Sorting SHALL order all cards of the column, also hidden ones: open questions, then tasks that came back, then urgent, normal and whenever, and equal ones by the time they were added. It SHALL happen once and be reversible with *Undo*.

#### Scenario: To review
- **WHEN** *To review* has finished tasks and below them one with a question, and the owner sorts it
- **THEN** the one with the question is on top

#### Scenario: To do
- **WHEN** the owner sorts *To do*
- **THEN** a returned task is above an urgent one, and an urgent one above the others

### Requirement: Menu of Done
The menu of *Done* SHALL also offer *Archive all*, which archives the cards that are shown.

#### Scenario: Left click
- **WHEN** the owner clicks *Done* and chooses *Archive all*
- **THEN** all shown cards are archived, and one *Undo* brings them back
