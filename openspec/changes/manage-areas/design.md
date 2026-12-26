# Design

## What an area is

Its name, as before. The table `area` only remembers names, and every write that gives a task or a digest an area adds it there. The list of areas is still the union of that table, the tasks and the digests, so an area written by an older Shive is not missed.

- Rejected: an identifier per area with a reference from the tasks. Existing columns would have to change their meaning, which an older Shive on the same board would not survive.
- Rejected: remembering only areas the owner has added. Moving the last task out of an area and back would lose it on the way.

Renaming to a name that exists is refused. It would merge two areas and their digests, and nothing could undo that.

## Typing a name

The name is typed in the bar, in a `Field` that takes the place of the *+*, also when an area is renamed; its chip is marked meanwhile. A field in the place of the chip itself would lose the text when an agent adds an area, because that rebuilds the chips. The edit ends like every other edit. A small window with a field would lose the text when the owner clicks beside it, which saves everywhere else.

## Too many areas

The strip of chips keeps scrolling, a button with a list of all areas appears beside it, and the chosen area is brought into view.

- Rejected: hiding the chips that do not fit behind *N more*. The chosen area would need a second place in the bar, and the chips would jump between bar and list whenever a number changes its width.
- Rejected: a second row. It would take height from the board for something used now and then.
