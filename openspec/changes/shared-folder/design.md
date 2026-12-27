# Design

## The board stays the working copy

Rules, search, undo and the live view need a database with transactions. The folder is a second form of the same content, and only the module `folder` knows it: `folder/text.rs` what a file looks like, `folder.rs` how both sides become the same.

- Rejected: the SQLite file itself in the project folder. Git cannot merge it, an agent in the cloud cannot read it, and tools that copy open files break it.
- Rejected: one file for all tasks. Two people who work on two tasks would always be in conflict.

## One merge instead of cases

For each file the board remembers the text on which both sides last agreed. Three versions are enough to decide everything field by field: what only one side has changed is taken from it, and where both did, the file wins. Text that loses this way becomes a note of the task. So nobody has to find out who changed something, and an interrupted run is repaired by the next one.

- Rejected: comparing times. Git gives files the time of the checkout.
- Rejected: only a hash of the last text. It tells that both sides have changed, but not whether they contradict each other.

A file is written only when it no longer says what the board says. Its line ends, and fields and parts that Shive does not know, stay.

## When

`Store::sync` takes one project. The window calls it once a second and after each change of its own, for the open project; the MCP server before and after each tool. If neither the board nor the list of files (name, size, time) has changed since the last call, it is over after one look at the folder. Everything else happens under the write lock of the board, because several processes do it at the same time.

- Rejected: a call in every method that writes. There are twenty, and the next one would be forgotten.
- Rejected: watching the folder through Windows. It needs a thread and memory in every process and still misses changes made while nothing runs.

## Files that are gone

Git replaces files one after the other, so a file can be missing for a moment. While a file that is known or listed is missing, nothing is read or written until no file has come or gone for three seconds. Only then is its task deleted, and it can come back: with *Undo*, or with its file, for example on the next change of the branch. Its number and its file name stay the same.

`project.md` stands for the whole folder. Without it nothing is written and nothing deleted, because the usual reason is a branch without `.shive`.

The owner decides once. Unless the owner has turned the option off, a folder with `project.md` turns it on; after that only the owner does, or Git would turn it on again with every branch.

## The format

Markdown with a few fields at the top. The parts of a task begin with headings that carry the comment `<!-- shive -->`, so a description can have headings and lines of its own. The same mark inside a text is written with a backslash. Order and titles of all tasks are in `project.md`, which makes it a table of contents and keeps a moved card from touching any other file.

Paths of worktrees and the folder of the project stay out: they contain the name of the user. So do deleted tasks and settings of the window.

## Numbers

A file is named after the number that its task got first. On another board that number may be taken. Then the task has another number there, and the board remembers which file belongs to it.

## Trust

Files of `.shive` are read as the words of the owner and of agents, like `AGENTS.md`. Whoever opens the folder of a stranger should read them first, and the option says who can read them.
