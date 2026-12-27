## ADDED Requirements

### Requirement: Large view of a task
The owner SHALL be able to open the selected task in a dialog that shows its outcome, files, description, questions and all notes side by side, and that offers every action the panel offers for the task. The dialog SHALL follow changes made by agents. It SHALL stay open after a decision and close when the task leaves the panel. Closing it SHALL leave the panel with the same task.

#### Scenario: Answering with the description in view
- **WHEN** an agent has asked about a task with a long description and the owner opens the large view
- **THEN** description, proposal and questions are visible at once, and a click on an option answers

#### Scenario: Back to the panel
- **WHEN** the owner presses Esc in the large view
- **THEN** the board is as it was and the panel shows the same task

#### Scenario: Deleting in the large view
- **WHEN** the owner deletes the task there
- **THEN** the dialog closes and a message offers *Undo*

### Requirement: Messages in front of dialogs
Messages SHALL be visible and usable while a dialog is open, and using one SHALL NOT close the dialog. A message SHALL stay while the pointer is on it or on its button.

#### Scenario: Undo in the large view
- **WHEN** the owner deletes a note in the large view and chooses *Undo*
- **THEN** the note is back in its place and the large view is still open

#### Scenario: Pointing at the button
- **WHEN** the pointer rests on *Undo* for longer than the ten seconds of a message
- **THEN** the message is still there
