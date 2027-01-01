# The board costs agents less

## Why

Tokens are needed for the work itself. Agents called `brief` even to add or read one task, `start_task` repeated the standing notes each time, and `search` answered with up to 30 long lines.

## What changes

- `brief` is for the start of work, once per conversation. Adding, reading or correcting a task takes one call.
- `start_task` brings the owner notes, the beginning of the digest of the area and the rules for taking a task, each only when the conversation has not been told it or it has changed. `brief` is always complete.
- `search` shows ten short hits, open tasks first, and counts the rest.
- `add_tasks` points out a new area and names the known ones, because the agent may not have read them.
- Instructions, descriptions and answers do not repeat each other.

## Impact

- Specs: `agent-mcp`. Changes what `start_task` returns in *Claiming*.
