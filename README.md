# Shive

A small task board for one person and their coding agents. You set the direction, agents write and do the tasks, you check the results. The next agent reads one short brief instead of your whole code base.

![Shive](docs/images/board-dark.png)

- **Made for handing over work.** `brief` gives an agent the overview, your rules, the next tasks and what every part of the project already contains, in about a thousand tokens even with hundreds of finished tasks.
- **You stay in charge.** Notes you leave on a task or on the project are binding for agents. Only you can accept a finished task.
- **Almost no memory.** Around 1 MB for the MCP server and 10 MB for the app. Native Rust, no browser inside.
- **One file.** Everything is in `%USERPROFILE%\.shive\shive.db`. No account, no server, no network access.

Windows 10 (x64) or later.

## Install

You need [Rust](https://rustup.rs) with the MSVC build tools.

```powershell
git clone https://github.com/wrozny/Shive.git
cd Shive
powershell -ExecutionPolicy Bypass -File scripts\install.ps1
```

This builds Shive, copies it to `%LOCALAPPDATA%\Programs\Shive` and adds a Start menu entry.

## Connect an agent

In Shive open the project menu, choose *Copy command that connects an agent* and run it in a terminal. For Claude Code it looks like this:

```powershell
claude mcp add --scope user shive -- "$env:LOCALAPPDATA\Programs\Shive\shive-mcp.exe"
```

Any other MCP client works with the same program over stdio, without arguments:

```json
{ "mcpServers": { "shive": { "command": "C:\\Users\\<you>\\AppData\\Local\\Programs\\Shive\\shive-mcp.exe" } } }
```

The project is the Git repository the agent works in. It appears on the board with the first task, and all worktrees of a repository share it.

## How it works

1. Tell an agent the goal, for example with the `plan` prompt. It splits the goal into tasks.
2. Look over the route. Reorder, correct, add notes such as *use the existing parser*.
3. Agents claim tasks, do them and describe the outcome for whoever comes next.
4. Accept the result or send it back with a note.
5. From time to time run the `digest` prompt. Finished tasks fold into one short text per area.

| Tool | Purpose |
| --- | --- |
| `brief` | Everything needed to start; with `area` the full digest of one part |
| `get_task`, `search` | Details on demand |
| `add_tasks`, `update_task` | Define and correct the route |
| `start_task`, `finish_task` | Claim a task, hand it over for review |
| `add_note`, `write_digest` | Leave findings, fold finished work together |

The prompts `plan`, `next` and `digest` cover the recurring steps. The API is in English; agents write tasks and summaries in the language of the repository, whatever language you speak with them.

## Development

Start with [`AGENTS.md`](AGENTS.md). The design rules are in [`DESIGN.md`](DESIGN.md), the interface is described in [`docs/ui.md`](docs/ui.md).

```powershell
powershell -ExecutionPolicy Bypass -File scripts\check.ps1
```

## License

Shive is released under the [MIT license](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

The interface uses [Slint](https://slint.dev) under its royalty-free license.
