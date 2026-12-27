# Design

## Two columns

What the task is and what came of it stands on the left, what was said about it on the right. So the description is in view while a question is answered, and lines stay short enough to read in a wide window.

The outcome stands above the description, as in the panel: a finished task is opened to check it, and a long description would push the outcome out of sight.

- Rejected: one wide column. It would be the panel once more, with the same scrolling and longer lines.
- Rejected: a panel that can be made wider. It would take the place of the board for good, or need a second width to remember.

## One set of parts

`task.slint` holds the parts of a task, and the panel and the large view only arrange them. A new control is written once, and a part that is missing in one of the two is easy to see.

- Rejected: showing the panel itself in a wide dialog. Its order is made for one column.

The panel stays behind the dialog, so it keeps its scroll position. Both show the same `State`, so an edit in one of them is at once in the other.

## Messages

A dialog covers the whole window below the top bar, so a message of the window would be dimmed and a click on it would close the dialog. Every dialog therefore shows the messages itself, at the same place. Both copies count their ten seconds, but they share which message the pointer is on, so the one behind cannot take away what the owner is reading.

A message used to vanish under a pointer that rested on its button, because the button hid the pointer from the area beside it. The area is now around the content.

## Closing

The toolkit closes a popup at the first press outside of it, and nothing runs in a closed popup, so a text being typed in the large view was lost. Dialogs therefore cover the top bar as well, without dimming it, and close themselves: pressing beside the card ends the edit, letting go closes the dialog.

- Rejected: saving with every key. Esc could then no longer restore the text, and agents would read half sentences.
