# The priority says when, not where

## Why

*To do* is sorted by priority, so choosing one moves the card, and dragging a card changes its priority. The owner wants to arrange the cards freely and see the priority as a separate layer: do it now, or later. *High*, *normal* and *low* also do not say what they mean.

## What changes

- A card stays where the owner puts it. Neither does its priority move it, nor does moving it change its priority.
- Agents take the most urgent task first and among equal ones the upper one. `brief` lists *Next* in this order.
- The priorities are *Urgent*, *Normal* and *Whenever*, with an explanation beside the choice. The tools use the same words.

The owner chose the behaviour and the Polish names in the questions of the task.

## Impact

- Specs: `board`, `agent-mcp`, `desktop-app`. What contradicts this in the changes `task-options-and-questions` and `new-task-button` is corrected there, as it is not in the specs yet.
- Code: all three crates. One migration keeps the cards of an existing board where they were seen last.
- `high` and `low` are gone from the MCP tools. A running conversation keeps its older server, which goes on working on the same board.
