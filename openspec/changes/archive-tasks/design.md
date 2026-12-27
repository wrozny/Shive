# Design

`done_at` says since when a task is in *Done*, `archived_at` since when it is in the archive. Both belong to the state *done* and are cleared when a task leaves it, so sending an archived task back needs no rule of its own.

- Rejected: a fifth state `archived`. An older Shive shows unknown states as *To do*, so all archived tasks would return to the queue there.

The storage thread of the window archives. It knows when the next task is due and compares that with the clock, so an idle window does not ask the board. No other part has to do it: an archive nobody looks at makes no difference.

Tasks that were in *Done* before the upgrade get their 24 hours from then on. A task an older Shive has moved to *Done* has no time and waits for a click.

Bringing a task back starts the 24 hours again. Otherwise it would be gone at once.
