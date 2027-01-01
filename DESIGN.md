# Shive design rules

Rules for every feature and change. They describe how Shive behaves, not what it contains: the current layout, tokens, components and wording are in [`docs/ui.md`](docs/ui.md), the contracts in [`openspec/specs`](openspec/specs). Deviations need a decision of the owner, recorded in the spec of the change.

## Simplicity

- The board is the app. One window with a top bar, four columns and one panel. Without an open project a start screen takes the place of the board. No wizards, no message boxes.
- What is needed rarely, such as the settings, is out of the way: the last rows of a menu and a dialog. What concerns only the open project is in *This project's settings*, everything else in *Settings*. A new setting needs a reason why Shive cannot decide by itself.
- The panel shows the selected task and nothing else. It keeps its place when there is none, so that the board does not move. What belongs to the whole project is in its settings.
- The large view shows the same task with more room to read. Both are built from the parts in `task.slint`, so what can be done with a task can be done in both. Only the large view leads on to the next task, because it hides the board on which the owner would choose it.
- Layout and hierarchy explain the screen. No secondary labels or descriptions where position and contrast are enough. An option that other apps do not have gets an `InfoButton` beside it instead of a description.
- The most frequent actions need the fewest steps: adding a task is one click or `Ctrl+N`, a title and Enter; accepting one is a single click.
- Prefer Undo over asking. The one exception is deleting a project with all its data: it is only in the red tab *Danger* of the settings and has to be confirmed.

## Optimistic UI

### Division of work

- The UI thread changes state, works on data in memory and draws. Nothing else.
- All I/O and every computation that could exceed a frame run on the storage thread (`worker.rs`). What counts is the worst realistic case, not the usual one.
- Budget: at most 16 ms of UI thread work per event, visible reaction within 100 ms.

### Immediate reaction

- An action changes the screen without waiting for the disk. If the result depends on background work, show the intent first (selection, new column) and fill in the content later.
- Writes go to the storage thread in one ordered queue. A failed write is reported in a toast with *Try again*; nothing is reverted silently.

### Content that is not ready

- An area without content shows a skeleton of its final layout with a calm pulse, without an artificial delay or minimum time. What is known already, such as a task title, is shown at once.
- A spinner is never the only content of an area.
- Changes made by agents appear by themselves. There is no refresh button.

### Navigation

- Navigation never waits, never cancels running work and is never disabled. A newer request replaces an older one that has not been answered.
- Updates from outside never move the focus, the scroll position or a text that is being edited.

## Texts and languages

- Every text of the interface is translatable and changes at once when the language changes. Languages are named in their own language.
- Windows decides the language at the first start only. From then on it changes only when the owner chooses another one.
- What people and agents wrote is never translated.
- Layouts leave room for longer words; long texts are cut with an ellipsis, not clipped.

## One language of interaction

### States

- Everything clickable reacts to the pointer; nothing else does. Selection is a stronger state than hover, pressed is stronger than both.
- States are overlays of the text colour with fixed opacity (`Theme.hover`, `selected`, `pressed`), so they look the same on every surface and in both themes.
- Controls are built on `Pressable`. It provides hover, press, keyboard and accessibility; a new control does not draw its own.

### Pointer

- The arrow stays over buttons and cards, as in native Windows apps. Text fields use the text cursor. The hand cursor belongs to links in a text and to nothing else.

### Tooltips

- Only an icon that does not explain itself has a tooltip, and the text is its name. Close, plain text buttons and fields have none.
- The tooltip text is the accessible name.
- A tooltip is a `Plate` from `controls.slint`. Slint draws a frame of its own behind every tooltip. The plate hides it, so it has the same corners, 4 px, and tells its true width.
- An `InfoButton` explains the option beside it in one to three short sentences: when pointed at, and when pressed, so that it works with the keyboard as well.

### Colour

- The app follows the light or dark mode of Windows unless the owner chooses one in the settings.
- The chrome is monochrome. Colours come only from `Theme`: red for errors, for questions to the owner and for what destroys data, yellow for tasks that came back and were already worked on, blue for information and for agents at work. The Windows accent colour is not used.
- Areas are content and may be colourful. The colour is never the only carrier of information: the name stands next to the dot.
- Text has a contrast of at least 4.5:1 on its surface.

### Controls

- Controls come from `controls.slint`. Of the standard widgets only `ScrollView` and `ListView` are used, with the thin Fluent scroll bar.
- Something that is on or off is a `Check`. It applies at once.
- Buttons are plain or main. At most one main button is visible in an area.
- Sizes are those at a text size of 100 % and at 100 % in Windows. The whole window is scaled, so nothing in it adapts to the size of the text by itself. Frames and dividers are `Theme.line`, never 1 px, which disappears at a small size.
- Everything has to fit into the smallest window, 1020 × 540 px, also in Polish.
- Controls are 32 px high, rows of a menu 28 px, the top bar 52 px. Spacing uses multiples of 2 px, corners have a radius of 6 or 8 px.
- Keyboard focus is a clear ring in the text colour. Everything can be reached with Tab and used with Enter or Space.
- Lists reserve room for the scroll bar, so content does not shift when it appears.

### Window

- The app draws its whole window; nothing of it comes from Windows. The top bar is also the title bar: its empty parts move the window, a double-click maximizes it.
- Moving, resizing and snapping are left to Windows, so they feel as in every other app.
- The window buttons are as monochrome as the rest of the chrome, the close button included.

### Menus

- Choices and context menus are a `Menu` from `menu.slint` with rows built on `Pressable`. The menu of the toolkit is not used, because it does not follow the theme.
- What exists already is chosen from a list, never typed again.
- Choices stand in sections with a heading. The current choice has a check mark.
- A list that grows with use opens beside the menu, from a row with an arrow. It offers the ten most useful entries and, if there are more, a last row that opens all of them in a dialog. There is one such level, never a second.
- Every menu works with the keyboard: the menu key opens it, arrows move, right and left enter and leave the list beside it, Enter chooses, Esc closes. Opening a menu does not change the selection.
- Everything a drag can do is also in the context menu.
- `Ctrl+Z` takes back what was done last on the board.
- A button that takes the place of the one just clicked waits for a second, so that a double click decides only once.
- What concerns all cards of a column is in the menu of its name, which a left click opens. A right click is only for a single object.

### Dialogs

- Everything opens inside the main window. A dialog is a `Dialog` from `dialog.slint`: a card above the dimmed board, never a window of its own. The top bar is not dimmed. Only the folder picker belongs to Windows. There is one at a time, and the window waits for it.
- A dialog that shows an object instead of settings or a list, such as the large view, is built on `DialogBase` and has a head of its own that does not scroll.
- One choice out of several is a `Select` from `select.slint`: a field that opens a list of its own width.
- The settings of the app are grouped in tabs on the left. A tab exists only when it has settings. Those of a project are one page, because they are read together.
- A dialog has a title and a close button. Esc and a click beside the card close it as well. There is no *OK*: every choice applies at once. The exception is a dialog that makes something new, where there is nothing yet to apply a choice to: it ends with *Cancel* and one main button that names the action. Delegating has such a button too, and keeps what was typed until it is sent, also when the dialog is closed. Enter presses it, and the dialog stays open with everything typed until it has worked.
- What destroys data is red and asks with a `ConfirmDialog`. It says what is lost and what stays, names the object, and offers *Cancel* and *Confirm*, which can be pressed after five seconds.
- The keyboard stays within an open dialog. Afterwards the board is as it was.

### New cards

- A card that is new on the board fades in while it rises into its place, whoever added it. The cards below glide down.
- What the owner has added is on the screen: the column scrolls to it.

### Dragging

- A dragged card is the card itself, held where the owner took it. It follows the pointer without jumps from the first moment on. Its place closes, the cards around the pointer make room, and after the drop the card glides into the gap.
- What is on the screen before the drop is what stays after it. In an ordered column the card adapts to its new neighbours, not the other way round. A card dropped outside the columns goes back.
- Notes are dragged in the same way, by a handle, because their text can be selected and edited.

## Formatted texts

- Long texts on the board are Markdown and are shown by `Markdown` from `markdown.slint`: outcomes, digests, questions, and with `formatted` also a `Field`: descriptions, notes, the overview. Titles, names and answers are plain.
- A formatted field shows its source while it is edited.
- The format serves reading, not decoration: headings differ by size and weight, lists by their indent, code by its font and surface, and within a line by its weight as well, because the font is thin. No colours besides those of the text and of links.
- Nothing is left out. What Shive does not know stays text, markup included.
- A text never widens its surroundings. Lines wrap, only a table with too many columns scrolls sideways.
- Only addresses of the web are links, and they open in the browser. Other targets are shown as text.

## Where messages go

1. **Empty state** – nothing is wrong, there is just nothing to show. Says what to do next and offers it.
2. **Skeleton** – content is being loaded.
3. **Mark on the element** – a state of one element without an error, such as *an agent has already worked on this*. The blue dot in the corner of a card means news from outside of Shive and goes when the card is opened. The pulse line means that the conversation of its agent is open. It does not move, because nothing may be drawn while nothing happens. The red triangle means that an agent asked and waits for the answer. A finished task does not get it: the column *To review* says enough.
4. **Toast** – every error and every result that needs words.

The text of an error never stands next to an element or in a field, a message never appears in two places, and there are no message boxes or system notifications.

### Toasts

- One stack in the bottom right corner of the window, newest at the bottom, 360 px wide, above everything else, open dialogs included. It never takes the focus.
- The title names the event, the text gives the cause, at most one button offers the next step.
- Events disappear after 10 seconds; pointing at them or their button pauses that. A failed write and the news of a newer version stay until the owner answers or closes them.
- The same message is not repeated but counted (×N).

## Questions to the owner

- A question is answered where the task is: options as buttons below each other, the recommended one first, and below them a field for an answer in one's own words.
- One click answers. The chosen option stays marked and can be changed until an agent works with it.
- What the owner needs to know for the answer stands above the question. Buttons that would bypass it are not offered.

## Editing text

Every editable text is a `Field`. All of them end an edit in the same way:

| Action | Single line | Multiple lines |
| --- | --- | --- |
| Click elsewhere, Tab, close the window | saves | saves |
| Enter | saves | new line |
| Ctrl+Enter | saves | saves |
| Esc | restores the text | restores the text |

- A text is edited where it stands. No second field appears for it somewhere else, and nothing around it jumps.
- The source of a formatted text may be higher than the text was. This is the only movement allowed when an edit begins or ends: the upper edge stays, and while the source is shown the field does not get lower.
- A click into a formatted text begins an edit in the paragraph that was clicked. A click on a link opens the link, dragging selects.
- Saving an empty field restores the old text. Esc and an empty field show what is on the board, even if an agent has changed it meanwhile.
- The click that ends an edit also does what it was meant for: *Send back* first saves the note being typed.
- A title is a single line, even where it wraps: Enter saves it.
- Something new opens empty with the cursor in its first field. If it is left empty, it disappears without a message.
- Search filters while typing, keeps its text and has nothing to save.
- Switching to another window does not end an edit.

## Applying the rules

- Every change of the interface follows these rules and updates [`docs/ui.md`](docs/ui.md) in the same pull request. Review checks both.
- `scripts\check.ps1 -Part Lint` rejects colour literals and standard widgets outside the shared files.
