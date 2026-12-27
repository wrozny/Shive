## ADDED Requirements

### Requirement: Typing the name of an area
The name of an area SHALL be edited in its chip in the top bar, and that of a new area in a new chip behind the others. The chip SHALL be in view. A change by an agent SHALL NOT end the edit or lose the text.

#### Scenario: Rename
- **WHEN** the owner chooses *Rename* in the menu of an area
- **THEN** the cursor is in the chip, where the name was, and no other field appears

#### Scenario: Agent adds an area meanwhile
- **WHEN** an agent adds an area that comes before the one being renamed
- **THEN** the chip moves aside with the text typed so far, and the owner goes on typing
