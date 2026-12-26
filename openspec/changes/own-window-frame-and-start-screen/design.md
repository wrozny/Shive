# Design

## Window frame

`no-frame` with `WindowMoveArea`, `maximized`, `minimized` and `resize-border-width` of Slint. Windows still performs the move and the resize, so snapping, Win+arrow and Alt+F4 keep working, and no dependency is added.

- Rejected: handling `WM_NCHITTEST` ourselves. It would offer the snap layouts of Windows 11 above the maximize button, but needs a window procedure of our own.
- Rejected: a separate title bar above the top bar. It costs height and shows the project name twice.

A window without a frame has no shadow, so it draws a border line unless it is maximized.

## Menus

A `Menu` is a `PopupWindow` with `MenuItem` rows built on `Pressable`, which brings hover, press, focus ring, keyboard and accessibility. The toolkit keeps the popup inside the window and gives the focus back.

- Rows know their index, so that the arrow keys can move the focus through rows that partly come from a list.
- Sections with a heading instead of submenus: moving a card takes one click less, and there is no hover timing.
- Rejected: restyling `ContextMenuArea`. Its look belongs to the widget style and cannot be replaced.

## Open project

The view names what it shows: a project, the start screen, or whatever was shown last. `shive-core` remembers the last answer in the setting `project`, where 0 is the start screen. As long as it has never been set, the newest project opens, so the first project of an agent still appears by itself.

- Rejected: deriving it from `opened_at`. It cannot tell a closed project from the most recent one, which the list has to show first.

## Dragging

The card keeps its row in the model until it is dropped. A global holds what is in the hand and where the gap is; every row derives its own offset from it, and the offsets glide. On the drop the model changes to what the offsets already showed, so nothing jumps.

- The state belongs to no card: the row that started the drag is gone after a drop in another column, or when an agent changes the board meanwhile.
- Rejected: moving the row in the model during the drag. Every step would rebuild columns, and a snapshot from an agent would undo it.

## Language

The storage thread writes the language of Windows when it opens a board that has none. `State.language` is then always one of the listed languages, and *follows Windows* is no longer a state anything has to handle.
