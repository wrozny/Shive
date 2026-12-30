## ADDED Requirements

### Requirement: Taking back a decision
`Ctrl+Z` on the board and in the large view SHALL put the card that the owner moved to another column last back into its old place and open it. Pressed again it SHALL take back the one before. If a message that offers *Undo* is newer, it SHALL do that instead. While a text is edited the key SHALL change only the text. A task that has moved on since SHALL stay, and a message SHALL say so.

#### Scenario: Accepted by mistake
- **WHEN** the owner accepts a task in the large view and presses `Ctrl+Z` on the next one
- **THEN** the accepted task is back in its place in *To review* and open

#### Scenario: Agent was faster
- **WHEN** a task was sent back, an agent has started it, and the owner presses `Ctrl+Z`
- **THEN** the task stays in progress and a message says that it cannot be undone

### Requirement: Decisions count once
For one second after a decision, *Next to review* or *Add next task* these buttons SHALL NOT react, in the panel and in the large view.

#### Scenario: Double click
- **WHEN** the owner double-clicks *Accept* in the large view
- **THEN** one task is accepted, and the next one still waits
