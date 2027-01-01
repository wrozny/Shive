# Models renew themselves and efforts have their real names

## Why

- Codex warns that `model_reasoning_effort` is deprecated and wants `--effort`. The warning stands in the conversation of every delegated task.
- New models appeared only after a visit to the tab *Models*. The owner wants them where a model is chosen.
- Shive showed the words of the commands, such as `xhigh`. The apps call this level *Extra* (Claude Code) and *Extra High* (Codex).

## What changes

- Codex gets the effort with `--effort`. A version that does not know the option still gets the key.
- Opening the list of models shows the known ones at once and asks the program for new ones, which appear in the open list.
- The tab *Models* is gone. Where no models are known, *Check again* stands in place of the list.
- A program that is not installed can be chosen and then says what it needs, as the tab did.
- Levels of effort have the names of the app they belong to, in the dialog and in the list of agents.

## Impact

- Specs: `desktop-app`. Extends *Delegation* and *Available models* of `delegation`, and replaces the moment of asking in *Newest copy of a program* of `newest-codex-and-guides`.
