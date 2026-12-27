# Design

A task has a mark `handed`. It is set by default, so agents and an older Shive need not know it. Adding an empty task clears it, and so does moving a task from *To review* or *Done* to *To do*. That rule is `Card::handed_in`, which the board uses for writing and the window for showing the move at once.

- Rejected: clearing it on every move to *To do*. A task an agent gives back from *In progress* was never with the owner.
- Rejected: leaving an answered task in *To review* until it is handed over. It would wait there with all questions answered and without a red triangle, and an answer would do nothing one can see.
- Rejected: a fifth state. An older Shive would show it as *To do* and offer it to agents, and the board has four columns.

A task that is not handed over is left out of `brief` and `search`, as a draft was before. A pencil says so on the card. Without it a forgotten task would look like any other and wait forever. The red triangle is not used for it, because it means a question.

Handing over can be undone in the toast until an agent has started the task. The toasts move up while the button is there, so neither covers the other.
