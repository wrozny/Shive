# The conversation of a delegated agent can be read

## Why

The owner sees only the last words of an agent. What it does in between is hidden, conversations begun with `claude -p` are in no list of the Claude app, and the record is deleted as soon as the agent ends.

## What changes

- A click on a delegated agent in *Agents* opens its conversation in the same dialog, read-only: words as Markdown, every use of a tool as one line.
- While the agent works, the conversation goes on by itself.
- The record stays for as long as the run is listed: the 20 latest of each project, for a week.

## Impact

- Specs: `desktop-app`, `board`. Changes *Agents in view* and *Delegated runs* of `delegation`.
- Not included: results of tools, thoughts of the model, and conversations that the owner has begun elsewhere.
