# Working on `.shive` without Shive

## Why

In the cloud there is neither the window nor the MCP server. An agent there has only the files. It must be able to take a task, finish it and add another one without damaging the board.

## What changes

- Shive writes `.shive/README.md`: what the folder is, where to begin, how to take and finish a task, ask, leave a note and add a task, and what only the owner may do.
- A new task may have any file name. Shive gives it a number and renames the file.
- Reading forgives small things: missing fields, another order, other line ends, headings without the mark of Shive where nothing else can be meant.
- The rules of the board hold for files too: only the owner accepts, and what is to be reviewed needs an outcome.
- A file with a Git conflict, or one that cannot be read, is left alone. The board keeps its last good state and a message names the file.

## Impact

- Specs: `board`, `desktop-app`.
- Code: `folder.rs`, `folder/text.rs`, the text of the README, one message in the window. Depends on `shared-folder`.
