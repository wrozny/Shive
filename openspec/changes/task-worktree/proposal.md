# See in which worktree a task was taken up

## Why

- Agents work in many worktrees at the same time. The owner sees that a task is in progress or waits for review, but not where its changes are.

## What changes

- `start_task` and `update_task` take an optional `worktree`, the folder the agent works in. `get_task` returns the recorded one.
- Without it Shive records the folder of the server only if that is a linked worktree. Otherwise the place is unknown, and the answer to `start_task` asks for it in one line.
- The panel and the large view show it in a section *Worktree* between outcome and files.
- Some descriptions of tools are shorter, so that the list stays under its limit.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`.
- Code: `shive-core` with a migration that adds one column, `shive-mcp`, `shive`.
- Not included: the card, whose lower line is full, and the branch, which changes during the work and is gone after the merge.
