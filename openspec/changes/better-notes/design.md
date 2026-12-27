# Design

## Order

A note has a position, and without one its number counts. Moving a note deals the positions of its list out again in the new order. No position is added or lost, so a deleted note comes back where it was, and notes written by an older Shive still follow at the end.

- Rejected: a position halfway between the neighbours, as tasks have it. New notes take their place by number, and a note moved to the end would have to stay below the next number.

## Editing

The notes of an agent can be corrected as well, just as its overview can. They stay notes of the agent: a correction does not turn a hint into an order.

A list of notes grows and shrinks at its end and the other rows only change their content. Replacing all rows, as the cards do, would take away the field in which the owner is typing when an agent adds a note.

## Dragging

It looks like dragging a card: the note follows the pointer and the others make room. Notes differ in height, so each one decides by its own middle whether it moves aside, and the place of the drop is counted from those that did. The note only moves up and down, because there is nowhere else to put it. A little beyond the ends still counts as the first and the last place; farther away it goes back.

- Rejected: sharing the code with the cards. Those have a fixed height, four lists that scroll and a card above the whole window; one component for both would mostly consist of switches.
- Rejected: dragging the whole note. Pressing and moving selects text there.
