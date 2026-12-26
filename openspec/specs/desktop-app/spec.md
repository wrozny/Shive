# Desktop app

## Purpose

Where the owner sees the board, sets the direction and checks results. The rules for look and behaviour are in `DESIGN.md`.

## Requirements

### Requirement: First start
Without projects the window SHALL offer to open a folder and to copy the command that connects an agent. It SHALL otherwise open the project used last.

#### Scenario: Agent adds the first project
- **WHEN** an agent adds a task while the welcome screen is shown
- **THEN** the project and the task appear without any action

### Requirement: Live board
The window SHALL show changes made by agents within two seconds, without moving the focus or a text being edited.

#### Scenario: Agent finishes a task
- **WHEN** an agent finishes a task
- **THEN** its card moves to *To review* by itself

### Requirement: Planning
The owner SHALL be able to add tasks by typing, reorder and move them by dragging or with the context menu, edit every field, and narrow the board by area and by search.

#### Scenario: Filtered board
- **WHEN** an area is selected and the owner adds a task
- **THEN** the task belongs to that area

### Requirement: Review
The owner SHALL be able to accept a finished task or send it back with one click, with the outcome and the files in view.

#### Scenario: Note being typed
- **WHEN** the owner types a note and clicks *Send back* without saving the note first
- **THEN** the note is saved and the task is returned

### Requirement: Standing notes
The owner SHALL be able to leave notes on the project that every agent receives with `brief` and `start_task`.

#### Scenario: New rule
- **WHEN** the owner saves a standing note
- **THEN** the next `brief` of any agent contains it in full

### Requirement: Editing
Leaving a field, including by closing the window, SHALL save it to the task the edit began with. Esc SHALL restore the previous text.

#### Scenario: Switching tasks
- **WHEN** the owner edits a description and clicks another card
- **THEN** the first task has the new text and the second one is unchanged

### Requirement: Language
The interface SHALL follow the language of Windows, with English where there is no translation, and the owner SHALL be able to choose another one in the project menu. The choice SHALL take effect at once, SHALL be remembered, and SHALL NOT affect agents or the content of the board.

#### Scenario: Switching to Polish
- **WHEN** the owner chooses *Polski*
- **THEN** the interface is in Polish at once and after a restart, and the answers to agents stay the same

### Requirement: Failures
A failed write SHALL be reported with its cause and a way to repeat it, and SHALL NOT lose what was typed.

#### Scenario: Locked file
- **WHEN** the board file is locked while a task is added
- **THEN** a message offers *Try again*, which adds the task once the file is free

### Requirement: Budgets
With 300 tasks the app SHALL use less than 20 MB of private memory and less than 2 % of one processor core while idle.

#### Scenario: Idle window
- **WHEN** the window is open and nothing happens
- **THEN** both budgets hold
