# Desktop app

## Purpose

Where the owner sees the board, sets the direction and checks results. The rules for look and behaviour are in `DESIGN.md`.

## Requirements

### Requirement: First start
Without any project the start screen SHALL offer to open one and to copy the command that connects an agent. The first project an agent adds SHALL open by itself. Later the window SHALL open with what it showed last: a project or the start screen.

#### Scenario: Agent adds the first project
- **WHEN** an agent adds a task while the board has no project
- **THEN** the project and the task appear without any action

#### Scenario: Restart after closing a project
- **WHEN** the owner closes the project and starts the app again
- **THEN** the start screen is shown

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
The interface SHALL take the language of Windows at the first start and only then, with English where there is no translation. The owner SHALL be able to choose another one in the project menu and on the start screen. The choice SHALL take effect at once, SHALL be remembered, and SHALL NOT affect agents or the content of the board.

#### Scenario: Switching to Polish
- **WHEN** the owner chooses *Polski*
- **THEN** the interface is in Polish at once and after a restart, and the answers to agents stay the same

#### Scenario: Windows changes its language later
- **WHEN** the language of Windows differs from the one at the first start
- **THEN** the interface keeps its language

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

### Requirement: Projects
The owner SHALL be able to open a project from a folder, close the open one, and return to any other. Without an open project the window SHALL list all projects, most recently used first, with their folders. Closing a project SHALL NOT change it; removing one SHALL be reversible.

#### Scenario: Closing and reopening
- **WHEN** the owner chooses *Close project* and then clicks the project in the list
- **THEN** its board is shown again, unchanged

#### Scenario: Agent works while no project is open
- **WHEN** the owner closed a project and an agent adds another one
- **THEN** it appears in the list and the start screen stays

#### Scenario: Removing from the list
- **WHEN** the owner removes a project on the start screen and chooses *Undo*
- **THEN** the project is back with all its tasks

### Requirement: Window frame
The window SHALL have no frame of Windows. The top bar SHALL move the window, maximize and restore it on a double-click, and offer minimize, maximize and close. The edges SHALL resize the window, and snapping by Windows SHALL keep working.

#### Scenario: Double-click on the top bar
- **WHEN** the owner double-clicks an empty part of the top bar
- **THEN** the window is maximized, and restored by the next double-click

#### Scenario: Closing while typing
- **WHEN** the owner clicks the close button with an unfinished edit
- **THEN** the text is saved and the app ends

### Requirement: Menus
Menus SHALL be drawn by the app in the colours of its theme and SHALL work with the mouse and with the keyboard alone: the menu key opens the menu of the focused card, arrows move, Enter chooses, Esc closes.

#### Scenario: Card menu by keyboard
- **WHEN** the owner opens the menu of a card and chooses a column with the arrow keys and Enter
- **THEN** the card moves there and the menu is closed

### Requirement: Dragging
A dragged card SHALL follow the pointer as if it were taken out of its column. The other cards SHALL close the gap and make room where the card would land, and the card SHALL snap into that place. Dropped outside the columns it SHALL return. Nothing of the drag SHALL stay visible afterwards.

#### Scenario: Between two cards of another column
- **WHEN** the owner holds a card between two cards of another column and drops it
- **THEN** the lower one has moved down before the drop, and the card stays between them

#### Scenario: Dropped on the panel
- **WHEN** the owner drops a card outside the columns
- **THEN** all cards are back where they were

#### Scenario: Agent changes the board during a drag
- **WHEN** an agent adds a task while a card is in the hand
- **THEN** the drag ends as usual and leaves nothing behind
