# Own window frame, own menus and a start screen

## Why

The title bar of Windows and the menus of the toolkit have their own colours and shapes, so the window looks like three apps in one. *Open folder…* hides that a project is opened, there is no way to close one, and switching projects happens in a menu only.

## What changes

- The top bar is the title bar: it moves the window and has its own minimize, maximize and close buttons.
- Menus are a component of Shive, drawn with the tokens of the theme.
- *Open project…* and *Close project* replace *Open folder…*.
- Without an open project the window shows a start screen with the recent projects and the buttons that open a project or connect an agent.
- A dragged card is lifted out of its column: the other cards close the gap, make room where it is held, and it snaps in between them. Until now a label with its title followed the pointer and stayed behind after a drop in another column.
- The language is taken from Windows once, at the first start. *Same as Windows* is removed.

## Impact

- Specs: `desktop-app`.
- Code: `crates/shive`, project order and settings in `shive-core`. No migration: the open project is a row in the existing `setting` table.
- Boards without a chosen language get one at their next start.
