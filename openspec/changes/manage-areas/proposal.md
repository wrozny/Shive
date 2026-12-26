# Areas are managed in the top bar

## Why

- The area of a task is typed by hand, so a slip of the finger makes a new area.
- An area exists only as long as a task has it. The owner can neither prepare one nor rename it.
- With many areas the chips run out of the top bar, and nothing says that there are more.

## What changes

- A *+* behind the chips adds an area. It is typed right there.
- A right-click on a chip offers *Rename* and, for an area without tasks and digest, *Remove area*.
- The panel offers the areas in a list instead of a text field.
- Areas stay when their last task leaves. `brief` lists them all, so agents reuse them.
- When the chips do not fit, a button behind them opens a list of all areas. The chosen one is scrolled into view.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`.
- Code: all three crates. One migration: the table `area`.
