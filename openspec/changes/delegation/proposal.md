# Delegate tasks and see who works

## Why

- The owner has to open another app, find the project and write a prompt before an agent takes a task.
- *In progress* only says that an agent has taken a task once. A conversation that was closed looks like one that works.

## What changes

- *Delegate tasks…* in the project menu, below *Recent projects*. A dialog takes tasks one by one, an area, the whole project, standing notes to stress and words of the owner, and starts Claude Code or Codex with one model and one effort.
- The models come from the two command line programs themselves, without spending tokens, when the dialog is opened first and on *Check available models*. Without a program the dialog says so.
- The dialog lists the agents: who works, on what, where, the last thing it said, and *Stop*. The conversation is archived once it ends.
- *This project's settings* has instructions that every delegated agent gets.
- Cards in *In progress* and the open task tell whether the conversation of their agent is still there, also for agents that were not delegated.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`.
- Code: `shive-core` with a migration, `shive-mcp`, `shive`. The app uses `serde_json`, which the server already has; `shive-core` uses `windows-sys`, which is part of the app already.
- Not included: a conversation with a delegated agent in Shive. It asks through questions on the board.
