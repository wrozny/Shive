# Design

## Priority and order

Replaced by the change `priority-for-agents`.

## Questions

A question belongs to a task and keeps its options and the answer. The answer is binding like an owner note and stands beside its question in `get_task`. Until an agent starts the task the owner can change it, so a wrong click needs no *Undo*.

- Rejected: answers as owner notes. A changed answer would leave two contradicting notes, and options have no place in a note.
- Rejected: a fifth column for questions. The task needs the owner, and that is what *To review* means.

A waiting task offers no *Accept* and *Send back*: the answer is the verdict. Dragging it to *To do* does not count as an answer. The mark stays and agents still cannot start it.

The proposal is an ordinary agent note. While questions are open the notes stand above them, because the owner has to read the proposal first. The field for a new note never moves, so nothing being typed is lost when an agent asks.

## Marks of the owner

Only the owner clears *I'm not sure about this*, except for `ask_owner`, which clears it because the question took its place. `finish_task` refuses a task that still has the mark. Agents can set both marks and the priority when they add tasks, since the owner often dictates tasks in a conversation.

*Remember this* asks for attention and forces nothing: whether there is something worth keeping is only known afterwards. Such a task cannot be finished as routine, so its outcome stays in `brief` until a digest covers it.
