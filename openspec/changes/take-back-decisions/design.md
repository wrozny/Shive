# Design

The window remembers every card the owner puts into another column, not only the two buttons, because dragging a card to *Done* accepts it as well. It forgets them when it closes.

A message with *Undo* and a move share one order in time, so `Ctrl+Z` after deleting a task does not take back an older decision. Taking back opens the task, which shows what the key has done.

The storage takes a card back only while it is where the decision has put it. So a task that an agent has started meanwhile is not taken away from it.

- Rejected: a message with *Undo* after every decision. It would cover the notes of the next task each time.
- Rejected: a time of its own for every button. The next task has its buttons in the same place, so the wait belongs to the view.
