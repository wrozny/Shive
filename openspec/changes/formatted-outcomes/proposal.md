# What agents wrote is shown formatted

## Why

- The outcome of a task is what the owner decides on, and it is shown as a wall of text. Agents write Markdown anyway, so the owner reads asterisks, hashes and table rows full of pipes.

## What changes

- The texts of agents that the owner only reads are shown as Markdown: the outcome of a task, the digests of the areas and the questions.
- Headings in three sizes, bulleted, numbered, nested and ticked lists, tables, quotes, blocks of code, lines, and within a line bold, italic, struck through, code and links.
- A table that does not fit into the panel scrolls sideways.
- A link opens the browser. Only addresses of the web are links.
- A button beside *Outcome* copies the whole outcome as it was written.
- Whatever Shive does not format stays readable as text. The board and the answers to agents do not change.

## Impact

- Specs: `desktop-app`.
- Code: `shive` only. No migration.
- `pulldown-cmark` becomes a direct dependency. It is in the program already, because Slint brings it along.
- Not included: descriptions, notes and the overview, which can be edited, and telling agents about it. Both are tasks of their own.
