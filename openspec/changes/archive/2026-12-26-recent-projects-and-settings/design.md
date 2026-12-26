# Design

## Minimize

Rust calls `Window::set_minimized`, which applies the state at once, so there is no moment in which it can be lost.

- Rejected: setting the property from a timer after the fade. It depends on the length of an animation and is noticeably late.
- Rejected: `ShowWindow` through our own binding to Windows. Slint offers the same without one.

## List beside the menu

Menu and list are two `MenuCard`s in one popup, which grows while the list is open. The rows of the list are numbered after those of the menu, so one focus and one set of arrow keys serve both. The list opens by pointing, clicking, Enter or the right arrow. It follows the pointer a quarter of a second late, so crossing another row on the way to the list does not close it.

- Rejected: a second popup. The toolkit sends the pointer to the topmost popup only, so the menu would be dead while the list is open.
- Rejected: a second page in place of the menu, with a row that leads back. It was built first; the owner prefers the list beside it.

Rust cuts the list to ten, so the number exists in one place, and the interface only compares the two lists.

## Dialog

`Dialog` is a `PopupWindow` that covers everything below the top bar: a dimmed background and a card with a title, a close button and any content. Slint draws it inside the window, keeps Tab within it, closes it with Esc and gives the focus back. A menu gives the focus back when it closes, so the top bar opens the dialog only after that. A setting is a `Setting` row and a tab a component in `settings.slint`, so new ones are added beside the others.

- Rejected: a plain element above the board. Tab would reach the cards behind it.
- Rejected: a page in place of the board, like the start screen. The owner loses sight of the board for a single choice.

The list of the start screen becomes `ProjectList` and is used in the dialog as well. There it has no bin: the *Undo* of a removal would be behind the dialog.

## Drop-down list

`Select` is a `Pressable` that shows the current option and opens a `Menu` of its own width. Options are names and places in a list; Rust knows which code belongs to which place.

- Rejected: the `ComboBox` of the toolkit. It has the look of the widget style and a wheel that changes the value by accident.

## Theme

`Theme.choose` sets the colour scheme of the toolkit, so its scroll bars follow as well. For the theme of Windows the toolkit reports its scheme as unknown, therefore `Theme.dark` looks at a colour of the toolkit instead. A theme only a newer Shive knows counts as the one of Windows.
