# Every project counts its tasks from 1

## Why

Numbers are given across the whole board. The first task of a second project is #51 when the first one has fifty, which says nothing to the owner.

## What changes

- New projects begin with #1. Projects that exist keep their numbers and go on after their own highest one.
- Over MCP a number means the task of the project the agent works in. Tools that take a number accept `project` for another one.
- Files in `.shive` keep their numbers on every computer.

## Impact

- Specs: `board`, `agent-mcp`
