# Design

- **In the dialog, not in a terminal.** A terminal would show raw JSON or need a second program, and ended conversations could not be read in it. Rejected as well: a window or dialog of its own, because the list and the conversation are one step apart.
- **The record of the program is the only source.** `Reader` in `agents.rs` reads on from where it stopped and keeps only what is shown. Results of tools, most of the record, are skipped unparsed. Rejected: a table in the board, which would store everything twice and make every line a write.
- **One translation of events.** `parts` turns an event of either program into what people see. The last words in the list come from it too.
- **A channel of its own.** New lines arrive as `Event::Said`, not in the snapshot, so a talking agent does not load the board again. The number of the request tells late answers apart.
- **`ListView`.** Only the lines on the screen exist, and their Markdown is split when they appear. Rejected: a `ScrollView` with pages, which needs a button and memory for every line of a page.
- The view stays at the end until the owner scrolls up, and follows again once they are back at the end.
- **Tidying** compares the folders with the listed runs, when the board is opened and when a run begins. No date or count is kept in a second place.
