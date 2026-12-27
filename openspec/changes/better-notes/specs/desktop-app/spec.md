## ADDED Requirements

### Requirement: Changing notes
The owner SHALL be able to edit every note in place and to move it within its list by dragging and with the keyboard. An edited note SHALL keep its author. A note that an agent adds SHALL NOT disturb an edit.

#### Scenario: Correcting a note
- **WHEN** the owner changes the text of a note and clicks elsewhere
- **THEN** agents read the new text in the place of the old one

#### Scenario: Agent writes meanwhile
- **WHEN** an agent adds a note while the owner edits another one
- **THEN** the typed text stays and is saved to the note it belongs to

#### Scenario: Moving a note
- **WHEN** the owner drags a note above another one
- **THEN** the notes stand in the order that was shown during the drag
