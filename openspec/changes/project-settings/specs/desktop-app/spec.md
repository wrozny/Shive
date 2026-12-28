## ADDED Requirements

### Requirement: Settings of a project
The project menu SHALL offer *This project's settings* above *Settings*. The dialog SHALL contain the option to keep the tasks in the project folder, the standing notes, the overview and the digests of the open project. Turning the option off SHALL remove the files of Shive from the folder and keep all tasks on the board.

#### Scenario: Tasks in the folder and back
- **WHEN** the owner turns the option on and later off
- **THEN** `.shive` appears with all tasks and disappears again, and the board has not changed

### Requirement: Panel without a task
While no task is open the panel SHALL keep its place and SHALL say how to see a task.

#### Scenario: Closing a task
- **WHEN** the owner closes the open task
- **THEN** the columns keep their width
