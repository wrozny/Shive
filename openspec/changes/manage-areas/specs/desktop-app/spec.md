## ADDED Requirements

### Requirement: Managing areas
The top bar SHALL offer to add an area, and the menu of an area to rename it and, while nothing belongs to it, to remove it. Removing SHALL be reversible. A name that is taken SHALL be refused with a message.

#### Scenario: New area
- **WHEN** the owner presses the button behind the areas, types a name and presses Enter
- **THEN** the area is in the bar and in the list of every task

### Requirement: Choosing an area
The panel SHALL offer the area of a task as a list of all areas and SHALL NOT accept free text.

#### Scenario: Task in another area
- **WHEN** the owner opens the list in the panel and chooses an area
- **THEN** the task belongs to it

### Requirement: Many areas
When the areas do not fit into the top bar, a button SHALL open a list of all of them. The chosen area SHALL be visible in the bar.

#### Scenario: Area out of sight
- **WHEN** the owner chooses the last of thirty areas in that list
- **THEN** the board shows its tasks and the bar shows the area
