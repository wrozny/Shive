# Design

## The field knows both states

`Field` gets one property, `formatted`. It draws its own text formatted while it is not being edited, so everything else about editing stays in one place: who gets the text, what Esc does, what happens when an agent changes the text meanwhile.

- Rejected: a second component beside the field that is exchanged for it. The panel, the notes and the overview would each decide when to exchange them, and a note that is dragged would need it twice.

`Markdown` now takes a text and has it split by a pure callback. Slint calls it again only when the text changes. That replaces the table of split texts that `Board` kept, and rows from the board carry texts as they are.

The input stays behind the formatted text, without colour. So Tab finds it, and it is there with its text when the edit begins.

## A click that is not a click on a link

Slint reports a click on a link and nothing else, and a text that can be selected keeps the pointer for itself from the press to the release. An area in front of it would know about every click, but then links would neither open nor show the hand.

So the area in front is there only at the moment of a press, passes it on to the text and waits. The first thing it gets afterwards is the movement that Slint sends after a release. If no link was opened by then and the pointer has not moved, it was a click on the text.

- Rejected: editing begins with the press. A link could not be opened, and nothing selected.
- Rejected: a button for editing. Everything else in Shive is edited by clicking it.
- Rejected: drawing every word as an element of its own, to know which one is a link. It costs memory for every word and loses what Slint does for a line.

## The cursor

The source looks different from the formatted text, so the place of the click cannot be kept to the letter. Every block knows where it ends in the source, and the cursor goes there. In a long text the owner lands in the right paragraph.

## Movement

The source may be higher or lower than the formatted text. The upper edge of the field stays. While the source is edited, the field is never lower than the formatted text was, so what is below moves only when there is more to show.
