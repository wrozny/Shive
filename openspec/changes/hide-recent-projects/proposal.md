# Projects leave the list without losing anything

## Why

- The list of projects grows with every folder an agent works in, and the owner cannot shorten it.
- The bin on the start screen deletes the project with all its tasks. For tidying up that is far too much.

## What changes

- An *x* on every project of the lists takes it off them: beside the project menu, on the start screen and in the dialog. Its tasks stay, agents go on working on it, and *Undo* brings it back.
- Opening its folder brings it back as well.
- The open project has no *x*. Removing a project with its data stays in the project menu.

## Impact

- Specs: `desktop-app`.
- Code: `shive-core`, `shive`. One migration: a column of `project`.
