## MODIFIED Requirements

### Requirement: Dragging
A dragged card SHALL follow the pointer as if it were taken out of its column, without jumps from the first moment to the drop. The other cards SHALL close the gap and make room where the card would land, and after the drop the card SHALL glide into that place. Dropped outside the columns it SHALL return. Nothing of the drag SHALL stay visible afterwards.

#### Scenario: Between two cards of another column
- **WHEN** the owner holds a card between two cards of another column and drops it
- **THEN** the lower one has moved down before the drop, and the card stays between them

#### Scenario: Dropped on the panel
- **WHEN** the owner drops a card outside the columns
- **THEN** all cards are back where they were

#### Scenario: Agent changes the board during a drag
- **WHEN** an agent adds a task while a card is in the hand
- **THEN** the drag ends as usual and leaves nothing behind

#### Scenario: Small movements
- **WHEN** the owner takes a card and moves it back and forth close to its place
- **THEN** it moves exactly as far as the pointer and never jumps
