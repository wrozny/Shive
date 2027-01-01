# Shive

A small task board for one person and their coding agents. You set the direction, agents write and do the tasks, you check the results. The next agent reads one short brief instead of your whole code base.

![Shive](docs/images/board-dark.png)

- **Made for handing over work.** `brief` gives an agent the overview, your rules, the next tasks and what every part of the project already contains, in about a thousand tokens even with hundreds of finished tasks.
- **You stay in charge.** Notes you leave on a task or on the project are binding for agents. Only you can accept a finished task.
- **Almost no memory.** Around 1 MB for the MCP server and 10 MB for the app. Native Rust, no browser inside.
- **One file.** By default everything is in `%USERPROFILE%\.shive\shive.db`. No account, no server, no network access.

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

In Shive choose *Copy agent command*, on the start screen or in the project menu, and run it in a terminal. For Claude Code it looks like this:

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
2. Look over the route. Reorder, say what is urgent and what can wait, correct, add notes such as *use the existing parser*. Mark what you are not sure about, and agents propose before they build. A task you add yourself is ready for agents as soon as it has a title.
3. Agents take the most urgent task, among equal ones the upper one, treat it as a direction rather than a specification, and describe the outcome for whoever comes next. An open task shows in which worktree they work, and its card whether their conversation is still open.
4. A red triangle marks tasks with a question for you. Answer with one click or in your own words. Finished tasks wait in *To review*. Accept the result, or add notes and send it back. A yellow triangle marks what came back like this, until an agent takes it.
5. From time to time run the `digest` prompt. Finished tasks fold into one short text per area.

| Tool | Purpose |
| --- | --- |
| `brief` | Everything needed to start; with `area` the full digest of one part |
| `get_task`, `search` | Details on demand |
| `add_tasks`, `update_task` | Define and correct the route |
| `start_task`, `finish_task` | Claim a task, hand it over for review |
| `ask_owner` | Propose a solution and let the owner decide |
| `add_note`, `write_digest` | Leave findings, fold finished work together |

The prompts `plan`, `next` and `digest` cover the recurring steps. The API is in English; agents write tasks and summaries in the language you speak with them, even in an English repository.

## Delegate from Shive

With Claude Code or Codex installed and signed in, *Delegate tasks…* in the project menu starts an agent for you. Choose tasks, an area or the whole project, a model and an effort, and add what matters this time. Shive asks the programs for their models whenever you open the list, which uses no tokens. If the Codex app has brought a newer Codex than the one on your PATH, Shive uses that one. The agent is told to follow the instructions and skills in the project, also those made for the other program. Click the agent in the tab *Agents* to follow its conversation, or to read it afterwards. What every such agent should know, for example how to hand in results, belongs in *Instructions for delegated agents* in *This project's settings*.

The agent runs without a window, also after Shive is closed. Nobody can answer its prompts, so it works in the mode in which a second model checks risky steps: `--permission-mode auto` of Claude Code and `--approve-for-me` of Codex. It asks through questions on the board. Its conversation is archived when it ends.

## Tasks in the project folder

Everything stays in the one file of the board unless you turn on *Tasks in the project folder*, in *This project's settings* or when you create one. Then Shive also writes tasks, notes and digests as Markdown to `.shive` in the project folder and keeps both sides the same. Commit the folder, let somebody work on it elsewhere, get it back, and the board shows what has changed. Another computer with Shive loads the project from it by itself.

An agent in the cloud needs neither the window nor the MCP server. With the option on, Shive also adds a skill, `.claude/skills/shive/SKILL.md`, which Claude Code finds by itself; other agents find the same text in `.shive/README.md`. It tells how to take a task, hand it over, ask and add another one. Accepting stays with you: what a file calls done waits in *To review*.

Commit `.claude/skills/shive` too, and check that your `.gitignore` does not leave it out. For a project that begins in the cloud, put [the skill](crates/shive-core/src/folder/SKILL.md) there yourself: it also tells how to begin a board, which Shive takes over when you open the folder.

Everyone who gets the folder can read it, also in a public repository.

## Development

Start with [`AGENTS.md`](AGENTS.md). The design rules are in [`DESIGN.md`](DESIGN.md), the interface is described in [`docs/ui.md`](docs/ui.md).

```powershell
powershell -ExecutionPolicy Bypass -File scripts\check.ps1
```

## License

Shive is released under the [MIT license](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

The interface uses [Slint](https://slint.dev) under its royalty-free license.
