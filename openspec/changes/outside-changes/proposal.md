# What has changed in the folder

## Why

When a project comes back from the cloud, the owner wants to know at once what the agent has done, without comparing the board with memory.

## What changes

- A card that was changed or added through the files of `.shive` has a blue dot in its corner until the owner opens it. The dots outlast a restart.
- One message for each loading says how many tasks wait for review, are new, or have changed.
- Changes made in the window and by agents over MCP have neither, and neither has the first loading of a project.

## Design

The mark is a column of the task and is set wherever files are read, because an agent over MCP may read them before the window does. The column also says whether the owner was told, so the message comes once, even if the window was closed. The dot sits in the corner of the card: the bottom line is full, and there it cannot be taken for the dot of an area.

- Rejected: comparing two states in the window. It knows nothing about the time when it was closed.

## Impact

- Specs: `desktop-app`.
- Code: one migration, `folder.rs`, `store.rs`, the storage thread, `board.slint`, `toasts.slint`. Depends on `shared-folder`.
