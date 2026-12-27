# Notes can be edited and moved

## Why

- A note is typed once and stays as it is. To correct a word the owner has to delete it and write it again, and it then stands at the end.
- Agents read notes in the order in which they were typed, not in the order of their importance.

## What changes

- A note is a field like every other text: a click edits it, leaving it saves.
- With more than one note each has a handle. Dragging it moves the note, a click on it offers *Move up* and *Move down*.
- Agents get the notes in the order of the owner.
- This applies to the notes of a task and to the standing notes of the project.

## Impact

- Specs: `board`, `desktop-app`.
- Code: `shive-core`, `shive`. One migration: a column of `note`.
