# Design

## Blocks here, lines in Slint

Slint has an element for formatted text, but it knows only what is inside a paragraph, and refuses the whole text as soon as it meets a heading, a table, a quote, a block of code or HTML. So `markdown.rs` splits a text into blocks with the parser that Slint uses itself, and `markdown.slint` draws a block with what it needs: size, indent, mark, line, surface or cells. Bold, italic, code and links inside of a block stay the work of Slint.

The inside of a block is written anew from what the parser has read, with every other sign escaped. Pieces of the source would carry marks of the lists and quotes around them, and one `<area>` would make Slint refuse the paragraph.

- Rejected: a view of the web. It alone costs more memory than the whole app.
- Rejected: one long formatted text with the signs of the headings taken out. No sizes, no tables, no indent for the second line of an item.
- Rejected: a parser of our own for the few elements. It would differ from Slint in every rule about when an asterisk is a mark, and the parser is in the program anyway.

## Nothing is left out

An outcome is what the owner decides on, so text must not vanish because it looks like markup. A parser for web pages drops some: cells for which a table has no column, addresses of links that nobody uses (`[note]: text`), and the backslash in `C:\Shive\.worktrees`. These are put back. HTML is shown as it was written.

A line break stays a line break. In Markdown it would be a space, but agents and older outcomes put one thing per line.

## Tables

Every row divides its width by the same numbers, or the columns would not line up. They come from the letters of a column: its longest word is the least it gets, its longest line the most, and the room between is shared by need. The width of a letter is an estimate, because Slint tells the width of a text only to the element that shows it. If the least of all columns is more than there is, the table scrolls sideways.

- Rejected: columns of equal width. A number would take as much as a sentence, and the panel has 343 px.
- Rejected: always wrapping instead of scrolling. With six columns in the panel every word would be broken.

## Links

Only `http` and `https` can be opened. A link to a file would start whatever Windows connects with it, on the word of an agent, so its target is shown as text. The hand cursor over a link comes from Slint and is what everybody expects there. It is the only exception to the arrow.

## On the UI thread

`DESIGN.md` sends every computation that could exceed a frame to the storage thread. Splitting an outcome of 86 kB took 32 ms in a build without optimization, one of 1 kB less than 1 ms. Outcomes have a few kB, so it stays on the UI thread, once for every text: `Board` keeps the blocks of what is on the screen. The same blocks are also what keeps a selection alive while agents change other tasks, because Slint does not build an element anew when its rows are the same.

## Selecting

Every block is an element of its own, so a selection ends at its border. The button beside *Outcome* covers the case that matters, passing the whole outcome on. It copies what the agent wrote, because that is what another agent or a pull request can use.

Text that is selected takes the keyboard focus without announcing it, so a description being typed would not be saved. While something is typed, the first press on a formatted text therefore only ends that edit.

- Rejected: a selection across blocks. It would mean drawing and measuring all text ourselves.
