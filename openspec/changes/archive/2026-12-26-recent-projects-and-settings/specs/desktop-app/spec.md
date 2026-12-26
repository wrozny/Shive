## MODIFIED Requirements

### Requirement: Language
The interface SHALL take the language of Windows at the first start and only then, with English where there is no translation. The owner SHALL be able to choose another one in the settings, and only there. The choice SHALL take effect at once, SHALL be remembered, and SHALL NOT affect agents or the content of the board.

#### Scenario: Switching to Polish
- **WHEN** the owner chooses *Polski*
- **THEN** the interface is in Polish at once and after a restart, and the answers to agents stay the same

#### Scenario: Windows changes its language later
- **WHEN** the language of Windows differs from the one at the first start
- **THEN** the interface keeps its language

### Requirement: Projects
The owner SHALL be able to open a project from a folder, close the open one, and return to any other. Without an open project the window SHALL list all projects, most recently used first, with their folders. The project menu SHALL offer the ten used last in a list that opens beside it and, when there are more, lead to the list of all of them. Closing a project SHALL NOT change it; removing one SHALL be reversible.

#### Scenario: Closing and reopening
- **WHEN** the owner chooses *Close project* and then clicks the project in the list
- **THEN** its board is shown again, unchanged

#### Scenario: Agent works while no project is open
- **WHEN** the owner closed a project and an agent adds another one
- **THEN** it appears in the list and the start screen stays

#### Scenario: Removing from the list
- **WHEN** the owner removes a project on the start screen and chooses *Undo*
- **THEN** the project is back with all its tasks

#### Scenario: More than ten projects
- **WHEN** the owner has twelve projects and chooses *Recent projects* in the project menu
- **THEN** the ten used last are offered, and *More projects…* opens the list with all twelve

### Requirement: Window frame
The window SHALL have no frame of Windows. The top bar SHALL move the window, maximize and restore it on a double-click, and offer minimize, maximize and close. The edges SHALL resize the window, and snapping by Windows SHALL keep working.

#### Scenario: Double-click on the top bar
- **WHEN** the owner double-clicks an empty part of the top bar
- **THEN** the window is maximized, and restored by the next double-click

#### Scenario: Closing while typing
- **WHEN** the owner clicks the close button with an unfinished edit
- **THEN** the text is saved and the app ends

#### Scenario: Minimizing
- **WHEN** the owner clicks the minimize button
- **THEN** the window is minimized, and returns from the task bar as it was

### Requirement: Menus
Menus SHALL be drawn by the app in the colours of its theme and SHALL work with the mouse and with the keyboard alone: the menu key opens the menu of the focused card, arrows move, Enter chooses, Esc closes. The right arrow or Enter opens a list beside the menu, the left arrow leads back.

#### Scenario: Card menu by keyboard
- **WHEN** the owner opens the menu of a card and chooses a column with the arrow keys and Enter
- **THEN** the card moves there and the menu is closed

## ADDED Requirements

### Requirement: Theme
The window SHALL follow the light or dark mode of Windows until the owner chooses light or dark in the settings, where the theme of Windows can be chosen again. The choice SHALL take effect at once and SHALL be remembered.

#### Scenario: Dark on a light Windows
- **WHEN** the owner chooses *Dark*
- **THEN** the window is dark at once and after a restart

### Requirement: Settings
Settings SHALL be grouped in tabs. They SHALL open from the last row of the project menu and from the start screen. They SHALL appear inside the window of the app, above the dimmed board, never as a window of their own. Esc, the close button and a click beside them SHALL close them. A choice SHALL apply at once.

#### Scenario: Opening and leaving the settings
- **WHEN** the owner chooses *Settings* in the project menu and presses Esc
- **THEN** the settings were shown above the board, and the board is as it was
