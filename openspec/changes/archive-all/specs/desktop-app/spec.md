## ADDED Requirements

### Requirement: Clearing Done
The owner SHALL be able to archive all tasks shown in *Done* at once, from a menu of the column and from the menu of its cards. Tasks hidden by an area or a search SHALL stay. The tasks SHALL be archived together or not at all, and one *Undo* SHALL bring back exactly those. No other column SHALL offer this, and neither SHALL *Done* while it is empty.

#### Scenario: Whole column
- **WHEN** the owner right-clicks beside the cards in *Done* and chooses *Archive all*
- **THEN** the column is empty, the tasks are in the archive, and a message tells their number

#### Scenario: Only one area
- **WHEN** an area is chosen and the owner archives all
- **THEN** the finished tasks of the other areas are still in *Done*

#### Scenario: Undo
- **WHEN** the owner chooses *Undo* in the message
- **THEN** all of these tasks are back in *Done*
