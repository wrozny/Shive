# Finished tasks move to an archive

## Why

- *Done* only ever grows. The owner can tidy it up only by deleting, which also takes the outcomes from the agents.

## What changes

- A task in *Done* can be archived in the panel and in its menu. After 24 hours in *Done* it is archived by itself.
- *Archived tasks* in the project menu opens a dialog with all of them. A click shows a task in the panel, a button brings it back to *Done*.
- Archiving tidies up the window only. Agents find and read archived tasks as before, and an outcome without a digest stays in `brief`.

The owner decided on the place of the archive, and on archiving by click and after 24 hours.

## Impact

- Specs: `board`, `desktop-app`.
- Code: `shive-core`, `shive`. One migration: two columns of `task`.
