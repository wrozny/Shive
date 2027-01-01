"""Scenarios about agents at work and about those that the owner starts from the window."""

import json
import os
import pathlib
import shutil
import sys
import time

from cases_mcp import plan
from harness import case, memory_mb

DIALOG = "Delegate tasks"


def programs(env, *names):
    """A folder with stand-ins for these programs, and the variables with which nothing else is found."""
    folder = env.path / "programs"
    folder.mkdir()
    shutil.copy(pathlib.Path(__file__).with_name("stand_in.py"), folder)
    for name in names:
        (folder / f"{name}.cmd").write_text(f'@"{sys.executable}" "%~dp0stand_in.py" {name} %*\n')
    path = f"{folder};{os.environ['SystemRoot']}\\System32"
    return folder, {"PATH": path, "LOCALAPPDATA": str(env.path / "local")}


def conversation(window, folder, name):
    """What a program was started with, once it was."""
    file = folder / f"{name}.json"
    window.wait(file.exists)
    return json.loads(file.read_text(encoding="utf-8"))


def kept(env):
    """The files that Shive has for conversations."""
    runs = env.home / "runs"
    return sorted(file.relative_to(runs).as_posix() for file in runs.rglob("*") if file.is_file())


def go_on(folder, *events):
    """Lets the stand-in at work say these events too."""
    partial = folder / "more.partial"
    partial.write_text("".join(json.dumps(event) + "\n" for event in events), encoding="utf-8")
    partial.rename(folder / "more")


def lines_of(dialog):
    """The lines of the open conversation that exist, with their heights on the screen."""
    handles = dialog.find(matchElementTypeName="PartLine")
    return [dialog.tool("get_element_properties", elementHandle=h)["absolutePosition"]["y"] for h in handles]


def bottom(element):
    return element["absolutePosition"]["y"] + element["size"]["height"]


def used(name, **arguments):
    """Claude Code uses a tool."""
    return {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": name, "input": arguments}]}}


def told(text):
    """Claude Code says something."""
    return {"type": "assistant", "message": {"content": [{"type": "text", "text": text}]}}


def delegate(window, project):
    """Opens the dialog and returns the view of it."""
    window.click(f"Project: {project}")
    window.click("Delegate tasks…")
    return window.inside(DIALOG)


def choose(dialog, window, name, option):
    dialog.click(name, "Combobox")
    window.click(option)


def value(dialog, name):
    return dialog.all(name, "Combobox")[0].get("accessibleValue")


def in_order(window, *options):
    """The open list has these options in this order."""
    window.shows(options[-1], "Button")
    tops = [window.all(name, "Button")[0]["absolutePosition"]["y"] for name in options]
    assert tops == sorted(tops), tops


@case
def window_agent_sign(env):
    """desktop-app / Sign of an agent: the owner sees whether the conversation about a task is still open.

    Steps: an agent starts a task and another one reads it; both end, the reader first; a new one takes the
    task over by naming its worktree, and finishes it.
    Expected: the card and the open task tell that an agent is there until the process of the first one
    ends, and then that it has left, which brief says too; the new agent is there again; a finished
    task has no mark.
    """
    folder = env.folder("Signs")
    agent, reader = env.agent(folder, modern=False), env.agent(folder)
    agent.send("initialize", {"protocolVersion": "2025-06-18", "clientInfo": {"name": "claude-code"}})
    plan(agent, "Alive")
    window = env.window()
    window.click("Alive")
    window.shows("Description")
    assert not window.all("Its agent is on it")
    agent.call("start_task", id=1)
    window.wait(lambda: len(window.all("Its agent is on it", "Image")) == 2)
    window.shows("Claude Code", "Text")
    reader.call("get_task", id=1)
    reader.call("update_task", id=1, body="Corrected by another one")
    reader.process.kill()
    window.shows("Corrected by another one")
    assert window.all("Its agent is on it", "Image")

    agent.process.kill()
    window.wait(lambda: len(window.all("Its agent has left", "Image")) == 2)
    assert not window.all("Its agent is on it")
    window.shows("Alive", "Button", within="In progress")

    heir = env.agent(folder)
    assert "left: the conversation of its agent has ended" in heir.call("brief")
    heir.call("update_task", id=1, worktree=str(folder))
    window.shows("Its agent is on it", "Image")
    window.shows("Unknown program")
    heir.call("finish_task", id=1, summary="Done.")
    window.hides("Its agent is on it")
    window.hides("Its agent has left")


@case
def window_delegate(env):
    """desktop-app / Delegation: chosen tasks go to the chosen program, model and effort.

    Steps: write instructions for the project and a standing note; open the dialog; open the models of both
    programs; choose Codex, a model and an effort, one task and the note, write something; delegate; let
    it end well; open the dialog in a new window.
    Expected: models have their full names, the newest of every family first, without hidden ones; the
    program runs in the folder of the project and its prompt has all of that and no other task; the dialog
    lists the agent with its last words; the task is not offered twice; when it ends a message says so, the
    conversation is archived and only its record is kept; the choice is remembered.
    """
    folder, variables = programs(env, "claude", "codex")
    project = env.folder("Shop")
    agent = env.agent(project)
    plan(agent, "First", "Second")
    agent.call("ask_owner", id=2, proposal="P", questions=[{"question": "Q", "options": ["1", "2"]}])
    plan(agent, "Third", area="ui")
    window = env.window(**variables)
    settings = window.project_settings("Shop")
    settings.type("Instructions for delegated agents", "Commit to a branch")
    settings.type("New note", "Use the parser")
    settings.click("Close")
    window.wait(lambda: "Use the parser" in agent.call("brief"))

    dialog = delegate(window, "Shop")
    dialog.wait(lambda: value(dialog, "Model") == "Opus 5.6")
    dialog.click("Model", "Combobox")
    in_order(window, "Opus 5.6", "Sonnet 5.6", "Haiku 4.5", "Opus 5.5")
    assert not window.all("Default (recommended)")
    window.key(window.ESCAPE)
    assert not dialog.all("Second", "Checkbox"), "it waits for an answer"
    assert not dialog.usable("Delegate"), "nothing is chosen yet"
    choose(dialog, window, "Agent", "Codex")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6-Astra")
    dialog.click("Model", "Combobox")
    in_order(window, "GPT-6-Astra", "GPT-6.1-Sol", "GPT-6-Luna", "GPT-6-Sol")
    assert not window.all("GPT-Hidden")
    window.click("GPT-6.1-Sol")
    choose(dialog, window, "Effort", "High")
    dialog.click("Third", "Checkbox")
    dialog.click("Use the parser", "Checkbox")
    dialog.type("What matters this time", "Quick please")
    dialog.click("Delegate")

    begun = conversation(window, folder, "codex-1")
    assert pathlib.Path(begun["folder"]) == project, begun
    options = " ".join(begun["options"])
    for part in ("exec --json --approve-for-me", "-m gpt-6.1-sol", "model_reasoning_effort=high", "shive-mcp.exe", "SHIVE_RUN"):
        assert part in options, options
    for part in ("#3 Third", "Quick please", "Use the parser", "Commit to a branch"):
        assert part in begun["prompt"], begun["prompt"]
    assert "First" not in begun["prompt"] and "Second" not in begun["prompt"]
    dialog.shows("Reading the board")
    dialog.shows("#3 Third")
    dialog.shows("GPT-6.1-Sol · High")
    dialog.shows("Main project folder")
    dialog.click("Tasks")
    dialog.shows("First", "Checkbox")
    assert not dialog.all("Third", "Checkbox")
    assert dialog.all("What matters this time", "TextInput")[0].get("accessibleValue", "") == ""

    (folder / "go").write_text("well")
    window.shows("Agent has finished")
    dialog.click("Agents")
    dialog.shows("All done.")
    dialog.shows("Finished")
    window.wait(lambda: (folder / "archived").read_text() == "thread-7")
    window.wait(lambda: kept(env) == ["1/conversation.jsonl"])

    dialog.click("Close")
    again = delegate(env.window(**variables), "Shop")
    again.wait(lambda: (value(again, "Agent"), value(again, "Model"), value(again, "Effort")) == ("Codex", "GPT-6.1-Sol", "High"))


@case
def window_delegate_models(env):
    """desktop-app / Available models: opening the list of models renews it, and efforts have the names of the app.

    Steps: open the dialog; let Codex get a new model; open the list of models and wait; choose the new one;
    look at the efforts of both programs; let Codex know no models and open the dialog in a new window of a
    new board; let it know them and check again.
    Expected: there is no tab for models; the new model appears in the open list and can be chosen; Codex calls
    its levels Light and Extra High, Claude Code Low and Extra; without models the dialog offers to check again.
    """
    folder, variables = programs(env, "claude", "codex")
    plan(env.agent(env.folder("Fresh")), "Task")
    (folder / "no-models").touch()
    window = env.window(**variables)
    dialog = delegate(window, "Fresh")
    dialog.wait(lambda: value(dialog, "Model") == "Opus 5.6")
    assert not dialog.all("Models")
    dialog.click("Effort", "Combobox")
    in_order(window, "Low", "High", "Extra")
    window.key(window.ESCAPE)

    choose(dialog, window, "Agent", "Codex")
    dialog.shows("Its models are not known yet.")
    (folder / "no-models").unlink()
    dialog.click("Check again")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6-Astra")
    dialog.click("Effort", "Combobox")
    in_order(window, "Light", "High", "Extra High")
    window.key(window.ESCAPE)

    (folder / "new-models").touch()
    dialog.click("Model", "Combobox")
    window.shows("GPT-6-Luna")
    window.shows("GPT-6.3-Astra")
    window.click("GPT-6.3-Astra")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6.3-Astra")


@case
def window_delegate_words(env):
    """desktop-app / Agents in view: an agent that only got words is listed with the task it makes of them.

    Steps: choose the whole project and none again; write what should be done; delegate to Claude Code; close
    the window while it works; let the agent fail; open a new window; delegate once more and stop it.
    Expected: the agent goes on without the window; it is listed once, with the task it has started; the
    new window tells why it failed; a stopped agent is gone and is listed as stopped.
    """
    folder, variables = programs(env, "claude", "codex")
    project = env.folder("Words")
    plan(env.agent(project), "One", "Two")
    window = env.window(**variables)
    dialog = delegate(window, "Words")
    dialog.wait(lambda: value(dialog, "Model") == "Opus 5.6")
    dialog.click("Choose several", "Combobox")
    window.click("The whole project")
    dialog.shows("Tasks: 2")
    dialog.click("Choose several", "Combobox")
    window.click("None")
    dialog.type("What matters this time", "Tidy up")
    dialog.click("Delegate")
    begun = conversation(window, folder, "claude-1")
    options = " ".join(begun["options"])
    assert "--permission-mode auto" in options and "--model claude-opus-5-6" in options, options
    assert "--effort" not in options and "bypass" not in options, options
    dialog.shows("#3 Made by the agent")
    assert len(dialog.all("Stop", "Button")) == 1 and len(dialog.all("Claude Code", "Text")) == 1
    window.shows("Made by the agent", "Button", within="In progress")
    window.process.kill()
    window.process.wait()

    window = env.window(**variables)
    window.shows("Its agent is on it", "Image")
    (folder / "go").write_text("No tokens left")
    window.shows("Agent has failed")
    window.shows("Its agent has left", "Image")
    dialog = delegate(window, "Words")
    dialog.shows("Made by the agent", "Checkbox")
    dialog.click("Agents")
    dialog.shows("No tokens left")
    dialog.shows("Failed")

    (folder / "go").unlink()
    dialog.click("Tasks")
    dialog.click("One", "Checkbox")
    dialog.click("Delegate")
    conversation(window, folder, "claude-2")
    dialog.shows("Reading the board")
    dialog.click("Stop")
    dialog.shows("Stopped")
    dialog.hides("Stop")
    window.wait(lambda: kept(env) == ["1/conversation.jsonl", "2/conversation.jsonl"])


@case
def window_delegate_missing(env):
    """desktop-app / Available models: a program that is not installed is named, the other one can be used.

    Steps: open the dialog with only Codex installed, then with neither.
    Expected: Codex is chosen by itself and its models are there; Claude Code is shown as missing; with
    neither, nothing can be delegated, and the dialog says what is needed.
    """
    folder, variables = programs(env, "codex")
    plan(env.agent(env.folder("Missing")), "Task")
    window = env.window(**variables)
    missing = "{} is not installed. Shive needs its command “{}”. Install it, then restart Shive."
    dialog = delegate(window, "Missing")
    dialog.wait(lambda: value(dialog, "Agent") == "Codex" and value(dialog, "Model") == "GPT-6-Astra")
    choose(dialog, window, "Agent", "Claude Code")
    dialog.shows(missing.format("Claude Code", "claude"))
    assert not dialog.all("Model", "Combobox")
    choose(dialog, window, "Agent", "Codex")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6-Astra")
    window.process.kill()
    window.process.wait()

    (folder / "codex.cmd").unlink()
    dialog = delegate(env.window(**variables), "Missing")
    dialog.wait(lambda: [e for e in dialog.find(matchElementTypeName="Missing")])
    dialog.click("Task", "Checkbox")
    dialog.shows("Tasks: 1")
    assert not dialog.usable("Delegate"), "there is nobody to do it"


@case
def window_delegate_as_at_home(env):
    """desktop-app / Delegation, Available models: a delegated Codex is the newest one and knows the guides of the project.

    Steps: open the dialog with an old Codex on the PATH; install its app, which brings a newer copy; open the
    dialog in a new window and delegate a task of a project that has instructions and skills for Claude Code.
    Expected: the new model is there without pressing anything and comes first; the newer copy does the work;
    its prompt names the instructions and every skill once, and no folder without one.
    """
    folder, variables = programs(env, "codex")
    project = env.folder("Guides")
    for place in (".claude/skills/release", ".claude/skills/style", ".agents/skills/style"):
        (project / place).mkdir(parents=True)
        (project / place / "SKILL.md").write_text("---\nname: x\n---\n")
    (project / ".claude/skills/empty").mkdir()
    (project / "CLAUDE.md").write_text("Be kind")
    plan(env.agent(project), "Task")
    window = env.window(**variables)
    dialog = delegate(window, "Guides")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6-Astra")
    window.process.kill()
    window.process.wait()

    app = env.path / "local" / "OpenAI" / "Codex" / "bin" / "5f0c"
    app.mkdir(parents=True)
    (app / "codex.cmd").write_text(
        f'@set STAND_IN_VERSION=0.180.0-alpha.5\n@"{sys.executable}" "{folder / "stand_in.py"}" codex %*\n'
    )
    window = env.window(**variables)
    dialog = delegate(window, "Guides")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6.3-Astra")
    choose(dialog, window, "Effort", "Extra High")
    dialog.click("Task", "Checkbox")
    dialog.click("Delegate")
    begun = conversation(window, folder, "codex-1")
    options = " ".join(begun["options"])
    assert "--effort xhigh" in options and "model_reasoning_effort" not in options, options
    assert begun["version"] == "0.180.0-alpha.5", begun
    assert "-m gpt-6.3-astra" in " ".join(begun["options"]), begun
    prompt = begun["prompt"]
    assert "Read CLAUDE.md in this folder" in prompt and "AGENTS.md" not in prompt, prompt
    for skill in ("release", "style"):
        assert prompt.count(f"skills\\{skill}\\SKILL.md") == 1, prompt
    assert "empty" not in prompt, prompt
    (folder / "go").write_text("well")
    window.shows("Agent has finished")


@case
def window_conversation(env):
    """desktop-app / Conversation of an agent: the owner follows an agent of either program and reads it afterwards.

    Steps: delegate to Claude Code and open its conversation; let it use tools and write; press Esc; open it
    again and let it end; open a new window and read it there; do the same with Codex, whose tool reports twice.
    Expected: what is said appears by itself, words as Markdown and every tool once in one line without its
    result; Esc leads back to the list; the last words are not repeated; the record outlives the window;
    a run whose record is missing says so.
    """
    folder, variables = programs(env, "claude", "codex")
    plan(env.agent(env.folder("Talk")), "One", "Two")
    window = env.window(**variables)
    dialog = delegate(window, "Talk")
    dialog.wait(lambda: value(dialog, "Model") == "Opus 5.6")
    dialog.click("One", "Checkbox")
    dialog.click("Delegate")
    dialog.shows("Reading the board")
    dialog.click("Conversation: #1 One")
    dialog.shows("Conversation", "List")
    dialog.shows("Reading the board")
    result = {"type": "user", "message": {"content": [{"type": "tool_result", "content": "Secret of the file"}]}}
    go_on(folder, used("Bash", command="ls\n-la", description="List files"), result,
          used("mcp__shive__brief"), told("## Plan\n\n- first\n- second"))
    for line in ("Bash: List files", "shive brief", "Plan", "first", "second"):
        dialog.shows(line, "Text")
    assert not dialog.all("Secret of the file")
    window.key(window.ESCAPE)
    dialog.hides("Conversation", "List")
    dialog.click("Conversation: #1 One")
    dialog.shows("Plan", "Text")
    go_on(folder, told("All done."))
    dialog.shows("All done.", "Text")
    (folder / "go").write_text("well")
    window.shows("Agent has finished")
    dialog.shows("Finished", "Text")
    dialog.hides("Stop")
    assert len(dialog.all("All done.", "Text")) == 1
    window.process.kill()
    window.process.wait()

    (folder / "go").unlink()
    window = env.window(**variables)
    dialog = delegate(window, "Talk")
    dialog.click("Agents")
    dialog.click("Conversation: #1 One")
    dialog.shows("Plan", "Text")
    dialog.click("All agents")
    dialog.click("Tasks")
    choose(dialog, window, "Agent", "Codex")
    dialog.click("Two", "Checkbox")
    dialog.click("Delegate")
    dialog.click("Conversation: #2 Two")
    command = {"id": "item_1", "type": "command_execution", "command": '"C:\\x\\powershell.exe" -Command "git status"'}
    go_on(folder, {"type": "item.started", "item": command},
          {"type": "item.completed", "item": {**command, "aggregated_output": "clean"}},
          {"type": "item.completed", "item": {"id": "item_2", "type": "agent_message", "text": "It is **clean**"}})
    dialog.shows("It is clean", "Text")
    assert len(dialog.all("Shell: git status", "Text")) == 1
    (folder / "go").write_text("No tokens left")
    dialog.shows("No tokens left")
    dialog.shows("Failed", "Text")

    shutil.rmtree(env.home / "runs" / "1")
    dialog.click("All agents")
    dialog.click("Conversation: #1 One")
    dialog.shows("Nothing was kept of this conversation.")


@case
def window_conversation_long(env):
    """desktop-app / Conversation of an agent: a long record neither blocks the window nor fills the memory.

    Steps: let an agent say 1 500 texts and use 6 000 tools with 60 MB of results; open its conversation;
    let it go on; scroll up and let it go on; scroll back to the end and let it go on.
    Expected: the end is shown within three seconds and takes less than 12 MB; the view follows the agent at
    the end, and stays where it is once the owner has scrolled up. Records of runs that are not listed are removed.
    """
    folder, variables = programs(env, "claude")
    plan(env.agent(env.folder("Long")), "One")
    (env.home / "runs" / "999").mkdir(parents=True)
    window = env.window(**variables)
    window.wait(lambda: not (env.home / "runs" / "999").exists())
    dialog = delegate(window, "Long")
    dialog.wait(lambda: value(dialog, "Model") == "Opus 5.6")
    dialog.click("One", "Checkbox")
    dialog.click("Delegate")
    dialog.shows("Reading the board")
    result = {"type": "user", "message": {"content": [{"type": "tool_result", "content": "x" * 10_000}]}}
    events = []
    for i in range(1500):
        events += [told(f"Step **{i}** is done.\n\n- " + "a few more words " * 20)]
        events += [used("Bash", description=f"Command {i}.{k}") for k in range(4)] + [result] * 4
    go_on(folder, *events, told("End of the first part"))
    dialog.shows("End of the first part")
    before = memory_mb(window.process)[0]
    started = time.time()
    dialog.click("Conversation: #1 One")
    dialog.shows("Bash: Command 1499.3", "Text")
    opened, taken = time.time() - started, memory_mb(window.process)[0] - before
    report = f"opened in {opened:.1f} s, {taken:.1f} MB"
    assert opened < 3 and taken < 12, report

    go_on(folder, told("It goes on"))
    lines = dialog.all("Conversation", "List")[0]["handle"]
    dialog.wait(lambda: bottom(dialog.all("It goes on", "Text")[0]) <= bottom(dialog.all("Conversation", "List")[0]))
    window.tool("scroll_element", elementHandle=lines, deltaX=0, deltaY=3000)
    dialog.hides("It goes on", "Text")
    place = lines_of(dialog)
    go_on(folder, told("Unseen"))
    window.wait(lambda: "Unseen" in (env.home / "runs" / "1" / "conversation.jsonl").read_text()[-500:])
    time.sleep(2)
    assert lines_of(dialog) == place
    window.tool("scroll_element", elementHandle=lines, deltaX=0, deltaY=-9000)
    dialog.shows("Unseen", "Text")
    go_on(folder, told("Seen again"))
    dialog.shows("Seen again", "Text")
    (folder / "go").write_text("well")
    window.shows("Agent has finished")
    return report
