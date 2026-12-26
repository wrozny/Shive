## ADDED Requirements

### Requirement: Adding a task
A button above *To do* and `Ctrl+N` SHALL add an empty task to the selected area, open it in the panel and put the cursor into its title. Enter SHALL save the title. The column SHALL scroll to the new card.

#### Scenario: Two tasks by keyboard
- **WHEN** the owner presses `Ctrl+N`, types a title, presses Enter and does the same again
- **THEN** both tasks are in *To do* in this order

#### Scenario: Long column
- **WHEN** *To do* has more cards than fit and the owner adds a task
- **THEN** the new card is on the screen

### Requirement: New cards are animated
A card that is new on the shown board SHALL move into its place visibly while the cards below glide down.

#### Scenario: Agent adds a task
- **WHEN** an agent adds an important task while the board is shown
- **THEN** its card appears above the others, which glide down

## MODIFIED Requirements

### Requirement: Planning
The owner SHALL be able to add tasks, reorder and move them by dragging or with the context menu, edit every field, and narrow the board by area and by search.

#### Scenario: Filtered board
- **WHEN** an area is selected and the owner adds a task
- **THEN** the task belongs to that area
