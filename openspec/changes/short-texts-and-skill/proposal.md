# Short descriptions, and a skill for agents without Shive

## Why

Agents describe tasks in walls of text that the owner has to read. And an agent in the cloud does not know Shive: nobody tells it to look into `.shive`.

## What changes

- The instructions, the tool and the prompt ask for two to five short sentences or points.
- A description by an agent may have 1 000 characters. A longer one is refused with the reason.
- With the tasks in the project folder Shive also writes `.claude/skills/shive/SKILL.md`, which agents find by themselves. `.shive/README.md` has the same guide.
- The guide tells how to begin a board in a project that has none.

## Impact

- Specs: `agent-mcp`, `board`
