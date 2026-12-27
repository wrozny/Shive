## ADDED Requirements

### Requirement: Hand-over button
While an open task with a title is with the owner and no question is open, the panel SHALL show *Hand over to agent* in its bottom right corner, wherever the text is scrolled to. Pressing it SHALL save a text that is being typed first, SHALL hand the task over, and SHALL be reversible with *Undo*. No message SHALL cover the button.

#### Scenario: Long task
- **WHEN** the panel is scrolled to the top of a long task that is not handed over
- **THEN** the button is visible and works without scrolling

#### Scenario: Note being typed
- **WHEN** the owner types a note and presses the button
- **THEN** the note is saved, and the agent that starts the task reads it

### Requirement: Marks for the hand-over
A card in *To do* that is with the owner SHALL carry a pencil. A card that has been with the owner before and is handed over again SHALL carry a yellow triangle until an agent starts it.

#### Scenario: Correction
- **WHEN** the owner sends a task back, adds a note and hands it over
- **THEN** its card shows the pencil first, then the yellow triangle, and neither once an agent works on it
