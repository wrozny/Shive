# Done can be cleared at once

## Why

- *Done* empties itself only after 24 hours. Until then the owner has to archive one card after the other.

## What changes

- A right-click on the column *Done* offers *Archive all*. The menu of its cards has the same row, because a full column leaves little room beside them, and that menu also works with the keyboard.
- *All* is what the owner sees: a chosen area or a search narrows it down.
- One message with the number of tasks and one *Undo* for all of them. There is no question before.
- The other columns and an empty *Done* have no such menu.

## Impact

- Specs: `desktop-app`.
- Code: `shive-core`, `shive`. No migration, nothing changes for agents.
