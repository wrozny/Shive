"""Scenarios about agents at work and about those that the owner starts from the window."""

import json
import os
import pathlib
import shutil
import sys

from cases_mcp import plan
from harness import case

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

    Steps: write instructions for the project and a standing note; open the dialog; look at the models of
    both programs; choose Codex, a model and an effort, one task and the note, write something; delegate; let
    it end well; open the dialog in a new window.
    Expected: models have their full names, the newest of every family first, without hidden ones; the
    program runs in the folder of the project and its prompt has all of that and no other task; the dialog
    lists the agent with its last words; the task is not offered twice; when it ends a message says so, the
    conversation is archived and the files of Shive are gone; the choice is remembered.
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
    dialog.click("Models")
    dialog.shows("GPT-6-Luna")
    names = ["Opus 5.6", "Sonnet 5.6", "Haiku 4.5", "Opus 5.5"]
    tops = [dialog.all(name, "Text")[0]["absolutePosition"]["y"] for name in names]
    assert tops == sorted(tops), tops
    names = ["GPT-6-Astra", "GPT-6.1-Sol", "GPT-6-Luna", "GPT-6-Sol"]
    tops = [dialog.all(name, "Text")[0]["absolutePosition"]["y"] for name in names]
    assert tops == sorted(tops), tops
    assert not dialog.all("GPT-Hidden") and not dialog.all("Default (recommended)")

    dialog.click("Tasks")
    assert not dialog.all("Second", "Checkbox"), "it waits for an answer"
    assert not dialog.usable("Delegate"), "nothing is chosen yet"
    choose(dialog, window, "Agent", "Codex")
    dialog.wait(lambda: value(dialog, "Model") == "GPT-6-Astra")
    choose(dialog, window, "Model", "GPT-6.1-Sol")
    choose(dialog, window, "Effort", "high")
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
    dialog.shows("GPT-6.1-Sol · high")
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
    window.wait(lambda: not list((env.home / "runs").iterdir()))

    dialog.click("Close")
    again = delegate(env.window(**variables), "Shop")
    again.wait(lambda: (value(again, "Agent"), value(again, "Model"), value(again, "Effort")) == ("Codex", "GPT-6.1-Sol", "high"))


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
    window.wait(lambda: not list((env.home / "runs").iterdir()))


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
    dialog.click("Models")
    dialog.shows(missing.format("Claude Code", "claude"))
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
    dialog.click("Task", "Checkbox")
    dialog.click("Delegate")
    begun = conversation(window, folder, "codex-1")
    assert begun["version"] == "0.180.0-alpha.5", begun
    assert "-m gpt-6.3-astra" in " ".join(begun["options"]), begun
    prompt = begun["prompt"]
    assert "Read CLAUDE.md in this folder" in prompt and "AGENTS.md" not in prompt, prompt
    for skill in ("release", "style"):
        assert prompt.count(f"skills\\{skill}\\SKILL.md") == 1, prompt
    assert "empty" not in prompt, prompt
    (folder / "go").write_text("well")
    window.shows("Agent has finished")
