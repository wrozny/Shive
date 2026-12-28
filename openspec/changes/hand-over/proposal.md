# The owner hands a task over when it is ready

> Superseded by the change `no-hand-over`: a task with a title is ready for agents at once.

## Why

- An agent can take a task while the owner is still describing it: a new one as soon as it has a title, a returned one before the first correction is written.
- Nothing tells the owner that everything is said, and nothing on the board shows that a corrected task is with the agents again.

## What changes

- A new task belongs to the owner until *Hand over to agent* is pressed. So does a task that comes back from review: sent back, or with its last question answered. Agents neither see nor start it before that.
- The button floats in the bottom right corner of the panel, above the text that scrolls, and is there as long as the task waits for it.
- A pencil marks cards that are not handed over yet. A yellow triangle, described in the change `triangle-on-send-back`, replaces the orange arrow.
- Tasks added by agents are handed over from the start, because they come from a conversation with the owner.

The owner chose all of this in the questions of the task.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`. The requirement *Drafts* of the change `new-task-button` and the scenario *Answered* of `task-options-and-questions` are corrected there, as they are not in the specs yet.
- Code: `shive-core`, `shive-mcp`, `shive`. One migration: a column of `task`.
