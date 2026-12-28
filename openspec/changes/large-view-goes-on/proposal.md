# The large view leads on to the next task

## Why

The large view covers the board. To add a second task or to review the next one, the owner has to close it, choose a card and open it again.

## What changes

- A decision about a task in *To review* opens the topmost task left there. After the last one the dialog closes.
- A task in *To do* offers *Add next task*, also with `Ctrl+N`.
- The cursor is in the title of an empty task when the large view opens.
- A title that is being typed is saved when the next task is added with `Ctrl+N`, in the panel too. It was lost before.

This replaces the part of the change `large-task-view` that keeps the dialog on the task after a decision.

## Impact

- Specs: `desktop-app`
