# Design

The column `handed` stays in the board, because migrations only add. The upgrade sets it everywhere, so an older Shive does not go on hiding tasks.

- Rejected: hiding a task from agents while it is open in the window. The owner could not see why an agent refuses the task they just named, and a window left open would block it.
- A note that is being typed is saved by the click on *Send back*, so corrections written before that click always reach the agent.
