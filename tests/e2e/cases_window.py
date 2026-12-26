"""Scenarios played by the owner in the window, mostly together with an agent."""

import sqlite3
import time

from cases_mcp import plan
from harness import BIN, GUI, case, close_window, cpu_seconds, memory_mb


@case
def window_starts_empty(env):
    """desktop-app / First start: without projects the window explains the next step.

    Steps: open the window on an empty board, then let an agent plan a task.
    Expected: the welcome screen gives way to the new project without any action.
    """
    window = env.window()
    window.shows("Choose a project or connect an agent")
    plan(env.agent(env.folder("Fresh")), "From agent")
    window.shows("From agent", "Button", within="To do")
    window.hides("Choose a project or connect an agent")


@case
def window_plan_and_accept(env):
    """desktop-app / Review: the owner adds tasks, an agent does one, the owner accepts it.

    Steps: type two tasks in a row; an agent finishes the first; open it and accept.
    Expected: the agent sees both in order; the card moves to review and then to done by itself;
    afterwards the agent can no longer change the outcome.
    """
    agent = env.agent(env.folder("Plan"))
    agent.call("add_note", text="hello")
    window = env.window()
    window.type("New task", "First" + window.RETURN + "Second" + window.RETURN)
    window.shows("Second", "Button", within="To do")
    queue = agent.call("brief").split("## Next\n")[1]
    assert queue.startswith("#1 [general] First\n#2 [general] Second"), queue

    agent.call("start_task", id=1)
    window.shows("First", "Button", within="In progress")
    agent.call("finish_task", id=1, summary="It works.")
    window.shows("First", "Button", within="To review")
    window.click("First")
    window.click("Accept")
    window.shows("First", "Button", within="Done")
    window.wait(lambda: "accepted by the owner" in agent.refused("finish_task", id=1, summary="Again"))


@case
def window_send_back_with_note(env):
    """desktop-app / Correcting: a half-typed note is saved by the click that sends a task back.

    Steps: open a finished task, type a note, click "Send back" without confirming the note.
    Expected: the agent finds the task under "Returned" and the note in the task.
    """
    agent = env.agent(env.folder("Back"))
    [task] = plan(agent, "Fix me")
    agent.call("finish_task", id=task, summary="Attempt one.")
    window = env.window()
    window.click("Fix me")
    window.type("New note", "Use the old format")
    window.click("Send back")
    window.shows("Fix me", "Button", within="To do")
    window.wait(lambda: "Returned by the owner" in agent.call("brief"))
    text = agent.call("start_task", id=task)
    assert "owner: Use the old format" in text and "Attempt one." in text, text


@case
def window_standing_note(env):
    """desktop-app / Standing notes: a project note is binding for every agent.

    Steps: type a note in the project panel and save it with Ctrl+Enter.
    Expected: brief and start_task of an agent contain it as an owner note.
    """
    agent = env.agent(env.folder("Rules"))
    [task] = plan(agent, "Any")
    window = env.window()
    window.type("New note", "No new dependencies")
    window.shortcut(window.RETURN)
    window.wait(lambda: "binding)\n- No new dependencies" in agent.call("brief"))
    assert "- No new dependencies" in agent.call("start_task", id=task)


@case
def window_drag(env):
    """desktop-app / Board: dragging reorders a column and moves tasks between columns.

    Steps: drag the third card above the first, then the first one to "In progress".
    Expected: the agent sees the new order and state.
    """
    agent = env.agent(env.folder("Drag"))
    first, second, third = plan(agent, "One", "Two", "Three")
    window = env.window()
    top = window.wait(lambda: window.all("One", "Button")[0])["absolutePosition"]
    window.drag("Three", top["x"] + 40, top["y"] + 5)
    order = f"## Next\n#{third} [core] Three\n#{first} [core] One\n#{second} [core] Two"
    window.wait(lambda: order in agent.call("brief"))
    [column] = window.all("In progress", "List")
    window.drag("One", window.span(column)[0] + 50, 300)
    window.shows("One", "Button", within="In progress")
    window.wait(lambda: f"## In progress\n#{first} [core] One" in agent.call("brief"))


@case
def window_edit_switch_cancel(env):
    """desktop-app / Editing: clicking away saves to the right task, Esc restores the text.

    Steps: type into the description of A, click card B, then type into B and press Esc.
    Expected: A has the new text, B keeps its own.
    """
    agent = env.agent(env.folder("Edit"))
    a, b = plan(agent, "A", "B")
    window = env.window()
    window.click("A")
    window.type("Description", "XX")
    window.click("B")
    window.wait(lambda: "XX" in agent.call("get_task", id=a))
    window.type("Description", "YY")
    window.key(window.ESCAPE)
    window.click("A")
    time.sleep(0.3)
    assert "YY" not in agent.call("get_task", id=b) and "XX" not in agent.call("get_task", id=b)


@case
def window_delete_undo(env):
    """board / Reversible deletion: Undo brings back a deleted note and a deleted task.

    Steps: delete the note of a task and undo; delete the task and undo.
    Expected: agents no longer see what is deleted; afterwards everything is back in place.
    """
    agent = env.agent(env.folder("Undo"))
    [task] = plan(agent, "Precious")
    window = env.window()
    window.click("Precious")
    window.type("New note", "Handle with care")
    window.shortcut(window.RETURN)
    window.click("Delete note")
    window.wait(lambda: "Handle" not in agent.call("get_task", id=task))
    window.click("Undo")
    window.wait(lambda: "Handle with care" in agent.call("get_task", id=task))
    window.click("Delete task")
    window.hides("Precious", "Button")
    window.wait(lambda: "no task" in agent.refused("get_task", id=task))
    window.click("Undo")
    window.shows("Precious", "Button", within="To do")
    text = agent.call("get_task", id=task)
    assert "Do Precious" in text and "Handle with care" in text, text


@case
def window_filter_search(env):
    """desktop-app / Finding: area chips and search narrow the board; new tasks join the area.

    Steps: choose area ui, add a task, show all areas, press Ctrl+F and search in capitals.
    Expected: only matching cards are visible; the new task belongs to ui.
    """
    agent = env.agent(env.folder("Find"))
    plan(agent, "Engine")
    plan(agent, "Żółty przycisk", area="ui")
    window = env.window()
    window.click("ui")
    window.hides("Engine", "Button")
    window.type("New task", "Menu" + window.RETURN)
    window.wait(lambda: "[ui] Menu" in agent.call("brief"))
    window.click("All")
    window.shows("Engine", "Button")
    window.shortcut("f")
    for character in "ŻÓŁTY":
        window.key(character)
    window.hides("Engine", "Button")
    window.shows("Żółty przycisk", "Button")


@case
def window_storage_failure(env):
    """desktop-app / Failures: a write that fails is reported and can be repeated.

    Steps: lock the board file from outside, add a task, wait for the message, unlock, try again.
    Expected: a message with "Try again" appears; afterwards the task is on the board.
    """
    agent = env.agent(env.folder("Lock"))
    plan(agent, "Existing")
    window = env.window()
    lock = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    lock.execute("BEGIN IMMEDIATE")
    window.type("New task", "Late" + window.RETURN)
    window.shows("Problem with the board file")
    lock.execute("ROLLBACK")
    lock.close()
    window.click("Try again")
    window.shows("Late", "Button", within="To do")
    assert "Late" in agent.call("brief")


@case
def visible_window_budget(env):
    """desktop-app / Budgets: the release app with a real window stays light and closes cleanly.

    Steps: 300 tasks, open the release build, wait three seconds, measure for eight, close it.
    Expected: private memory under 20 MB, under 2 % of one core while idle, exit code 0.
    """
    agent = env.agent(env.folder("Big"))
    for area in "abcdef":
        plan(agent, *[f"Task {i} with a title of ordinary length" for i in range(50)], area=area)
    process = env.spawn([str(BIN / "shive.exe")], env=env.variables())
    time.sleep(3)
    private, working_set = memory_mb(process)
    # The owner may be moving the pointer across the window, so the quietest second counts.
    seconds = []
    for _ in range(8):
        before = cpu_seconds(process)
        time.sleep(1)
        seconds.append(cpu_seconds(process) - before)
    load = min(seconds) * 100
    close_window(process)
    code = process.wait(timeout=5)
    report = f"private {private:.1f} MB, working set {working_set:.1f} MB, idle CPU {load:.1f} %, exit code {code}"
    assert private < 20 and load < 2 and code == 0, report
    return report


@case
def visible_window_close_saves(env):
    """desktop-app / Editing: closing the window saves the text that is being typed.

    Steps: type a description in a real window and close it with the title bar button.
    Expected: the process ends and the description is on the board.
    """
    agent = env.agent(env.folder("Close"))
    [task] = plan(agent, "Open end")
    window = env.window(visible=True)
    window.click("Open end")
    window.type("Description", "half a thought")
    close_window(window.process)
    assert window.process.wait(timeout=5) == 0
    assert "half a thought" in agent.call("get_task", id=task)


@case
def window_copy_agent_command(env):
    """desktop-app / First start: the copied command registers the MCP server next to the app.

    Steps: click "Copy agent command" on the welcome screen and paste into the search field.
    Expected: a message confirms it; the text is a complete command with the path of the server.
    """
    window = env.window()
    window.click("Copy agent command")
    window.shows("Command copied")
    plan(env.agent(env.folder("Any")), "One")
    window.shows("One", "Button")
    window.click("Search", "TextInput")
    window.shortcut("v")
    expected = f'claude mcp add --scope user shive -- "{GUI.with_name("shive-mcp.exe")}"'
    window.wait(lambda: window.all("Search", "TextInput")[0].get("accessibleValue") == expected)


@case
def window_language(env):
    """desktop-app / Language: the owner switches the language of the interface, and only that.

    Steps: choose Polski in the project menu, restart the window, choose "Same as Windows"
    (the suite sets SHIVE_LANG=en for it).
    Expected: the interface changes at once and remembers the choice; answers to agents and the
    content of the board stay as they were.
    """
    agent = env.agent(env.folder("Lang"))
    plan(agent, "Stays as written")
    before = agent.call("brief")

    def choose(window, *path):
        for label in path:
            window.click(label, None)

    window = env.window()
    choose(window, "Project: Lang", "Language", "Polski")
    window.shows("Do zrobienia", "List")
    window.shows("Stays as written", "Button")
    assert agent.call("brief") == before
    window.process.kill()

    window = env.window()
    window.shows("Do zrobienia", "List")
    choose(window, "Projekt: Lang", "Język", "Jak w Windows")
    window.shows("To do", "List")
