# Design

## Whether an agent is there

The MCP server lives exactly as long as the conversation that started it. Starting a task records the process of the server, by its number and the time it began, because Windows reuses numbers. The window asks Windows whether that process still runs.

- It proves an open conversation, not one that is thinking. The time of the last call to Shive stands next to it, so the texts do not claim more.
- Rejected: a heartbeat written by the server. An idle server would wake up and write for ever.
- Rejected: watching files of the worktree. It costs disk work all the time and says nothing while an agent reads.
- `get_task` does not change the record: others read tasks as well. `update_task` with the worktree does, which is how a resumed conversation reports back.

## Starting agents

`claude -p` and `codex exec` are started without a window, with the prompt as their input and their events in a file. The process does not depend on Shive, so closing the window stops nobody; the next window finds the run on the board and reads the file.

- Rejected: `claude --bg`. Its state needs another program of 200 MB every few seconds, and Codex has nothing like it.
- Whether a run worked is read from its last event, because the exit code is gone when the window was closed meanwhile.
- A finished `claude -p` conversation is in no list and can only be resumed by its number, so there is nothing to archive. For Codex `codex archive` is called.

## Permissions

Nobody can answer a prompt, so both get the mode in which a second model decides: `--permission-mode auto` and `--approve-for-me`. Never the modes without any check. Shive's own tools are always allowed, and the server beside the app is passed along, so delegation needs no setup.

## Models

- Claude Code answers the `initialize` request of its stream protocol with its models, before any message is sent. `--safe-mode` keeps hooks and plugins of the owner from running.
- Codex prints its catalogue with `codex debug models`.
- The newest model of every family comes first, families in order of strength, then the older ones. The order within a family is that of the program.
- Rejected: a list in the code. It would be out of date with the next release.
