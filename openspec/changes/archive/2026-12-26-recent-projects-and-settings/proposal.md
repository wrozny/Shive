# Recent projects and settings out of the way, a minimize button that works

## Why

- The minimize button does nothing. Slint applies `minimized` a moment after it is set. While the button still fades from hovered to pressed, Slint first takes the state of the window from Windows again and the request is lost.
- The project menu lists every project, so it grows with each one and pushes everything else away.
- The language is chosen once and rarely again, yet it takes up space in the menu and on the start screen all the time.
- The theme always follows Windows. There is no way to have a dark Shive on a light Windows.

## What changes

- The minimize button minimizes the window.
- *Recent projects* is one row of the project menu. It opens a list beside the menu, as in the IDEs of JetBrains, with the ten projects used last and, if there are more, *More projects…*.
- *Settings* is the last row of the project menu and a button on the start screen. They have tabs. The first one, *Personalization*, has the language and the theme, both chosen from a drop-down list. The language can be chosen only there.
- The theme is the one of Windows, light or dark.
- Settings and the full list of projects open in a dialog: a card above the dimmed board, inside the window of Shive.

The owner decided to have settings with tabs, a theme of their own and a list beside the menu. Until now `DESIGN.md` ruled out all of them.

## Impact

- Specs: `desktop-app`.
- Rules: `DESIGN.md` and goal 5 in `AGENTS.md` allow one settings dialog and one list beside a menu.
- Code: `crates/shive`, one more setting in `shive-core`. No migration: the theme is a row in the existing `setting` table. Agents see no difference.
