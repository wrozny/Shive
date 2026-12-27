# Tasks in the folder of the project

## Why

The owner wants the tasks to travel with the code: define them, send the project to the cloud, get it back and see on the board what has changed. The board lies in the profile of one computer, where neither another computer nor an agent in the cloud can reach it.

## What changes

- An option *Tasks in the project folder*, off by default, in the panel of the project and in *Create project*. It writes the project, its tasks, notes and digests as text files to `.shive` in the project folder and keeps both sides the same.
- A folder that brings `.shive` along is loaded by itself, whoever opens it first: the owner, or an agent through MCP.
- Turning the option off removes the files that Shive wrote. Everything stays on the board, and *Undo* writes them again.
- When the folder disappears, the board keeps everything and the owner is told.

## Impact

- Specs: `board`, `desktop-app`, `agent-mcp`.
- Code: a new module `folder` in `shive-core`, one call in the storage thread and one around each MCP tool. One migration.
- A project without the option works as before, and nothing is made in its folder.
