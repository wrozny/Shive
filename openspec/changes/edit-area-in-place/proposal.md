# Edit the name of an area where it stands

## Why

Renaming an area opens a second field at the end of the bar, away from the name it changes. The owner expects the name itself to become editable.

## What changes

- *Rename* turns the name in the chip into editable text. The chip keeps its place, its dot and its number, and grows with the text.
- *+* adds a chip behind the others with the cursor in it.

## Impact

- Specs: `desktop-app`.
- Code: `topbar.slint`, `controls.slint`, `board.rs`. `DESIGN.md` gets the rule for all texts.
