# Agents develop the direction and keep the picture of the app small

## Why

- An agent that takes a task word for word delivers every point of it and still an app nobody can use. The owner has seen this happen with a similar tool: work on the project made it worse instead of better. Nothing in Shive tells agents that a task is a direction.
- The next agent needs a compact picture of the whole app. Today the overview has no agreed content or length, although every session pays for it.
- Every finished task is announced in `brief` until a digest covers it, even a fix that leaves nothing to know. That costs tokens and hides what matters.

## What changes

- The server tells agents how to take a task: as a direction. They fill its gaps so that the result is good to use, keep what works, put neighbouring work on the board, ask when the direction itself is open, and check the result the way the owner would use it. `start_task` repeats the core in one sentence, because agents are often sent straight to a task.
- The server says which context belongs where: the whole app in the overview, one part in its digest, one task in its summary, nothing for a fix.
- `finish_task` takes `routine` for work that leaves nothing to know. It never appears among the outcomes of `brief`.
- An agent cannot save an overview of more than 2 000 characters. The refusal says where the details belong.

## Impact

- Specs: `agent-mcp`, `board`.
- Code: `crates/shive-mcp`, one parameter in `shive-core`. No migration, no change of the window.
