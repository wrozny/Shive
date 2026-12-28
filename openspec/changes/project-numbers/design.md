# Design

The task keeps its `id`, which the window, notes and questions use, and gets a `number` that people and agents see. Only `tools.rs` translates between them.

A trigger gives the number. So there is one place for it, and an older Shive that adds a task without a number does not break the board. The highest number is kept in the project, because a deleted task disappears for good after a week and its number must not come back.

- Rejected: numbering existing tasks anew. Commits, digests, notes and files name them.
- Rejected: `id` as part of a key together with the project. Migrations only add, and every table refers to `id`.
