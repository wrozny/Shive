# A task can be read in a large view

## Why

- The panel is 380 px wide. A long description, the proposal of an agent, its questions and the notes are read there piece by piece, and the description is out of sight while a question about it is answered.

## What changes

- A button at the top of the task panel opens the task in a dialog that takes nearly the whole window.
- Its head stays in place: area, number, the buttons that decide about the task, title, priority and marks. Below it stand two columns that scroll on their own: outcome, files and description on the left, questions and notes on the right.
- Everything the panel can do with a task can be done there as well. The panel itself stays as it is.
- Messages appear in front of dialogs, so *Undo* can be reached while one is open.

## Impact

- Specs: `desktop-app`.
- Code: `shive`, interface only. No migration, nothing changes for agents.
