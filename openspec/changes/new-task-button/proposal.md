# A button adds a task

## Why

- The field above *To do* takes a title and nothing else. Whoever wants to describe the task has to find the new card and open it.
- A new card appears at the end of the column without a sign, often below the edge of the window.

## What changes

- A button *New task* takes the place of the field. It adds an empty task, opens it in the panel and puts the cursor into the title. `Ctrl+N` does the same.
- Enter in the title saves it, so several tasks can still be written one after another without the mouse.
- A task without a title is a draft: the window shows it as *Untitled*, agents do not see it and cannot start it.
- A draft in which nothing was written disappears when the owner leaves it.
- New cards move into their column visibly, those of agents as well. The column scrolls to the card the owner has added.

## Impact

- Specs: `board`, `desktop-app`.
- Rules: `DESIGN.md`.
- Code: all three crates. No migration.
