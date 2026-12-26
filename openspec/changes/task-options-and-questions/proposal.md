# Priority, doubts and questions to the owner

## Why

- The order of the cards is the only way to say what matters. A task that can wait looks like one that is urgent.
- The owner sometimes has an idea without being sure about it. An agent builds it anyway, and the owner finds out in review.
- An agent with a question can only leave a note. Nothing calls the owner, and nothing keeps another agent from starting the task before the answer.
- The owner knows best which decisions later agents will need, but cannot say so.

## What changes

- A task has a priority: high, normal or low. *To do* shows the most important tasks first, and agents work from the top to the bottom of that column.
- *I'm not sure about this*: an agent does not build the task but proposes a solution as a note and asks. The mark is then cleared.
- `ask_owner` hands a task with a proposal and one to four questions to the owner. Each has two to four options and room for an answer in the owner's own words. The task waits in *To review* and cannot be started or finished until everything is answered. The last answer sends it back to *To do*.
- *Remember this*: agents are told to keep what later agents need from this task.
- A red triangle marks every card that waits for the owner.
- A small *i* beside each of the two marks explains it.

The owner decided on the red triangle and on the explanations. Until now `DESIGN.md` kept red for errors and ruled out descriptions beside controls.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`.
- Rules: `DESIGN.md`.
- Code: all three crates. One migration: three columns and the table `question`.
- One queue instead of two: returned and answered tasks go to the top of their priority instead of forming a list of their own in `brief`, so that agents see the order of the window.
