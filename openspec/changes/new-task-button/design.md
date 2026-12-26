# Design

## Where the empty task lives

It is on the board from the start, with an empty title. So the panel needs no second mode: priority, marks, description and notes are saved as for every other task, and nothing is lost when the app ends.

- Rejected: a draft in the memory of the window, written with its title. Every field of the panel would need a second way to save, and a note cannot belong to a task that does not exist.
- Rejected: a column `draft`. An empty title says the same and needs no migration.

The number of the task comes from the storage thread, so the panel opens with the answer of that thread instead of at once. That takes a few milliseconds. The request travels like the one for a folder: it creates something and changes the view in one step, so no other request can come between.

## Leaving an empty draft

The storage thread knows which task was open and which one follows, and all edits before that have been written. It is the one place that sees every way of leaving: another card, Esc, another project, closing the window. It removes the task only if title, description and notes are all empty.

## Animation

Rust marks the cards that were not in the previous state of the same project, and counts for every other card how many new ones have pushed it down. A new card fades in while it rises into its place; the ones below glide down from where they were.

- Rejected: a row that grows from no height. The list decides by the height of its rows what it creates and how far it scrolls, so both would change while the column scrolls to the new card.
