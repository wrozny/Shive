# Descriptions, notes and the overview are formatted until they are edited

## Why

Agents write the descriptions of tasks, proposals in notes and the overview of the project too. The window shows them with asterisks and number signs, while the outcome beside them is formatted. The owner cannot use formats at all.

## What changes

- The description of a task, all notes and the overview are shown as Markdown.
- A click into the text shows its source in the same place, with the cursor at the end of the paragraph, item or table that was clicked. Tab does it as well.
- When the edit ends, however it ends, the formatted text is back.
- A click on a link opens the link. Dragging selects, as in an outcome.
- Titles, answers of the owner and texts being written for the first time stay plain.

## Impact

- Specs: `desktop-app`.
- Code: `shive`. `Field` moves to a file of its own. The board and the MCP server do not change.
