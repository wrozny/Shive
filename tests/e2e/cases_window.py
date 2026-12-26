"""Scenarios played by the owner in the window, mostly together with an agent."""

import sqlite3
import time

from cases_mcp import plan
from harness import BIN, GUI, Frame, case, close_window, cpu_seconds, memory_mb


@case
def window_starts_empty(env):
    """desktop-app / First start: without projects the window explains the next step.

    Steps: open the window on an empty board, then let an agent plan a task.
    Expected: the start screen gives way to the new project without any action.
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
def window_drag_moves_cards(env):
    """desktop-app / Dragging: the other cards close the gap and make room, and nothing stays behind.

    Steps: drag the second card of a long column between two cards of the next one.
    Expected: during the drag the card below moves up, one from below the edge appears, and the
    lower card of the target moves down; after the drop they stay there and the hand is empty.
    """
    agent = env.agent(env.folder("Room"))
    plan(agent, *[f"Task {number}" for number in range(1, 13)])
    for task in plan(agent, "Upper", "Lower"):
        agent.call("start_task", id=task)
    # Slower, so that a busy machine sees the cards on their way, but done before the drag ends.
    window = env.window(SLINT_SLOW_ANIMATIONS="2")
    window.shows("Lower", "Button")
    before = {name: window.top(name) for name in ("Task 2", "Task 3", "Lower")}
    assert window.top("Task 10") is None
    [column] = window.all("In progress", "List")
    seen = []
    for _ in window.dragging("Task 2", window.span(column)[0] + 100, before["Lower"] + 40):
        if window.held():
            seen.append((window.top("Task 3"), window.top("Lower"), window.top("Task 9")))
    room = before["Lower"] + 88
    assert any(t3 and low and t3 < before["Task 3"] and low > before["Lower"] for t3, low, _ in seen), seen
    assert any(low and before["Lower"] < low < room for _, low, _ in seen), f"the cards glide: {seen}"
    assert any(t9 for _, _, t9 in seen), f"a card comes up from below the edge: {seen}"
    window.wait(lambda: not window.held())
    assert (window.top("Task 3"), window.top("Lower")) == (before["Task 2"], room)
    window.shows("Task 2", "Button", within="In progress")
    assert window.top("Task 2") == before["Lower"]


@case
def window_drag_cancelled(env):
    """desktop-app / Dragging: a card that is dropped outside the columns goes back.

    Steps: drop a card on the panel; then drop another one on the panel while an agent adds and
    starts tasks, which replaces the rows of the board.
    Expected: every time the cards are back in their order and the hand is empty.
    """
    agent = env.agent(env.folder("Back"))
    first, second, third = plan(agent, "One", "Two", "Three")
    window = env.window()
    places = [window.wait(lambda: window.top(name)) for name in ("One", "Two", "Three")]
    window.drag("One", 880, 200)
    window.wait(lambda: not window.held())
    window.wait(lambda: [window.top(name) for name in ("One", "Two", "Three")] == places)

    added = False
    for _ in window.dragging("Two", 880, 200):
        if not added and window.held():
            added = bool(plan(agent, "Four"))
    window.shows("Four", "Button", within="To do")
    window.wait(lambda: not window.held())
    window.wait(lambda: [window.top(name) for name in ("One", "Two", "Three")] == places)
    assert f"#{first} [core] One\n#{second} [core] Two\n#{third} [core] Three" in agent.call("brief")


@case
def window_drag_scrolled(env):
    """desktop-app / Dragging: a scrolled column keeps its place, and the card lands where it is dropped.

    Steps: scroll a column of 14 cards to its end; drag its last card up by two places.
    Expected: the card is between the two it was dropped between.
    """
    agent = env.agent(env.folder("Scroll"))
    plan(agent, *[f"Task {number}" for number in range(1, 15)])
    window = env.window()
    window.shows("Task 1", "Button")
    window.tool("scroll_element", elementHandle=window.all("Task 3", "Button")[0]["handle"], deltaY=-3000)
    window.wait(lambda: window.top("Task 14"))
    target, x = window.top("Task 12"), window.all("Task 14", "Button")[0]["absolutePosition"]["x"]
    window.drag("Task 14", x + 96, target + 40)
    window.wait(lambda: not window.held())
    window.wait(lambda: window.top("Task 14") == target)
    window.wait(lambda: window.top("Task 12") == target + 88)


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

    Steps: type a description in a real window and close it from outside, as Alt+F4 does.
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

    Steps: click "Copy agent command" on the start screen and paste into the search field.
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
    """desktop-app / Language: Windows decides at the first start only, afterwards the owner.

    Steps: start on a Polish Windows, restart on an English one, choose English in the settings
    of the project menu, restart on the Polish one, choose Polski in those of the start screen.
    Expected: the first language stays until the owner chooses another, which applies at once and
    after a restart; answers to agents and the content of the board stay as they were.
    """
    agent = env.agent(env.folder("Lang"))
    plan(agent, "Stays as written")
    before = agent.call("brief")

    window = env.window(windows_language="pl-PL")
    window.shows("Do zrobienia", "List")
    window.process.kill()
    window = env.window(windows_language="en-US")
    window.shows("Do zrobienia", "List")
    window.click("Projekt: Lang")
    window.hides("English")
    window.click("Ustawienia")
    window.click("Język", "Combobox")
    window.click("English")
    window.shows("Settings", "Groupbox")
    window.key(window.ESCAPE)
    window.shows("To do", "List")
    window.shows("Stays as written", "Button")
    assert agent.call("brief") == before
    window.process.kill()

    window = env.window(windows_language="pl-PL")
    window.shows("To do", "List")
    window.click("Project: Lang")
    window.click("Close project")
    window.shows("Settings", "Button")
    window.hides("Polski")
    window.click("Settings")
    window.click("Language", "Combobox")
    window.click("Polski")
    window.click("Zamknij")
    window.shows("Ostatnie projekty", "List")


@case
def window_projects(env):
    """desktop-app / Projects: projects are closed, listed, reopened and removed.

    Steps: with two projects close the open one; let an agent add a third; restart; remove one
    and undo; open another.
    Expected: the start screen stays until a project is chosen, lists the one used last first,
    and the board of a reopened project is unchanged.
    """
    agent = env.agent(env.folder("Alpha"))
    plan(agent, "In alpha")
    window = env.window()
    window.shows("In alpha", "Button")
    plan(env.agent(env.folder("Beta")), "In beta")
    window.click("Project: Alpha")
    window.click("Recent projects")
    window.click("Beta")
    window.shows("In beta", "Button")
    window.click("Project: Beta")
    window.click("Close project")
    window.shows("Recent projects", "List")
    plan(env.agent(env.folder("Gamma")), "In gamma")
    window.shows("Gamma", "Button")
    window.process.kill()

    window = env.window()
    window.shows("Recent projects", "List")
    top = lambda name: window.wait(lambda: window.all(name, "Button")[0])["absolutePosition"]["y"]
    assert top("Beta") < top("Alpha"), "the project used last comes first"
    before = agent.call("brief")
    remove = min(window.all("Remove this project from Shive", "Button"), key=lambda e: abs(e["absolutePosition"]["y"] - top("Alpha")))
    window.tool("click_element", elementHandle=remove["handle"])
    window.hides("Alpha", "Button")
    window.click("Undo")
    window.shows("Recent projects", "List")
    window.click("Alpha")
    window.shows("In alpha", "Button", within="To do")
    assert agent.call("brief") == before


@case
def window_recent_projects(env):
    """desktop-app / Projects: the project menu offers ten projects beside it and leads to all of them.

    Steps: with ten projects point at "Recent projects", at another row and click it again; add
    two more; choose the second project of the list with the keyboard alone, after a detour with
    Left; open the full list and choose the oldest.
    Expected: the list opens and closes beside the menu, which stays; "More projects…" is offered
    only once there are more than ten; the list has the ten used last, the dialog all twelve; the
    chosen project opens and dialog and menu are gone.
    """
    def add(numbers):
        for number in numbers:
            plan(env.agent(env.folder(f"Project {number:02}")), f"Task {number:02}")

    def listed():
        """Numbers of the projects in the list, from top to bottom."""
        rows = [(row["absolutePosition"]["y"], n) for n in range(1, 13) for row in window.all(f"Project {n:02}", "Button")]
        return [n for _, n in sorted(rows)]

    add(range(1, 11))
    window = env.window()
    window.click("Project: Project 10")
    window.shows("Settings", "Button")
    assert listed() == [], "the list is closed at first"
    window.hover("Recent projects")
    window.wait(lambda: sorted(listed()) == list(range(1, 11)))
    window.hides("More projects…")
    window.hover("Copy agent command")
    window.wait(lambda: not listed())
    window.click("Recent projects")
    window.wait(listed)
    window.shows("Settings", "Button")
    assert window.span(window.all("Settings", "Button")[0])[1] <= window.span(window.all("Project 05", "Button")[0])[0]
    window.key(window.ESCAPE)
    window.hides("Settings", "Button")

    add([11, 12])
    window.click("Project: Project 10")
    window.key(window.DOWN)
    window.key(window.DOWN)
    window.key(window.RIGHT)
    window.shows("More projects…", "Button")
    window.key(window.LEFT)
    window.hides("More projects…")
    window.key(window.RETURN)
    window.shows("More projects…", "Button")
    recent = window.wait(listed)
    assert len(recent) == 10, recent
    window.key(window.DOWN)
    window.key(window.RETURN)
    window.shows(f"Task {recent[1]:02}", "Button")
    window.hides("More projects…")

    def open_all():
        window.click(f"Project: Project {recent[1]:02}")
        window.click("Recent projects")
        window.click("More projects…")
        window.shows("Recent projects", "Groupbox")
        window.hides("More projects…")

    open_all()
    window.hides("Remove this project from Shive")
    window.key(window.ESCAPE)
    window.hides("Recent projects", "Groupbox")
    open_all()
    oldest = min(set(range(1, 13)) - set(recent))
    row = window.wait(lambda: window.all(f"Project {recent[1]:02}", "Button")[0])
    window.tool("scroll_element", elementHandle=row["handle"], deltaY=-3000)
    window.click(f"Project {oldest:02}")
    window.shows(f"Task {oldest:02}", "Button")
    window.hides("Recent projects", "Groupbox")


@case
def window_settings(env):
    """desktop-app / Settings: they open above the board and leave it as it was.

    Steps: select a task; open the settings with the keyboard as the last row of the project menu;
    choose a language with the keyboard; choose another one with the mouse; press Esc in the open
    list and once more; open the settings again and click beside the card.
    Expected: they are part of the only window, the keyboard stays within them, Esc closes the
    list first, each way closes the settings, and the task is still selected.
    """
    plan(env.agent(env.folder("Set")), "Chosen")
    window = env.window()
    window.click("Chosen")
    window.shows("Description", "TextInput")
    window.click("Project: Set")
    window.shows("Settings", "Button")
    window.key(window.UP)
    window.key(window.RETURN)
    window.shows("Settings", "Groupbox")
    window.shows("Personalization", "Button")
    window.hides("Settings", "Button")
    assert len(window.tool("list_windows")["windowHandles"]) == 1
    # Close, Personalization, Language, Theme, and round to Language again.
    for _ in range(7):
        window.key(window.TAB)
    window.key(window.RETURN)
    window.shows("Polski", "Button")
    for key in (window.DOWN, window.DOWN, window.RETURN):
        window.key(key)
    window.shows("Ustawienia", "Groupbox")
    window.hides("English", "Button")

    window.click("Język", "Combobox")
    window.click("English")
    window.shows("Settings", "Groupbox")
    window.click("Theme", "Combobox")
    window.shows("Dark", "Button")
    window.key(window.ESCAPE)
    window.hides("Dark", "Button")
    window.shows("Settings", "Groupbox")
    window.key(window.ESCAPE)
    window.hides("Settings", "Groupbox")
    window.shows("Description", "TextInput")

    window.click("Project: Set")
    window.click("Settings")
    window.shows("Settings", "Groupbox")
    window.click("To do", "List")  # Its middle is beside the card, which is above it.
    window.hides("Settings", "Groupbox")
    window.shows("Description", "TextInput")


@case
def window_theme(env):
    """desktop-app / Theme: the owner chooses light, dark or the theme of Windows.

    Steps: choose Dark, restart, choose Light, then "Same as Windows".
    Expected: the window changes at once each time and is still dark after the restart; in the end
    it looks as before the first choice.
    """
    plan(env.agent(env.folder("Look")), "One")
    window = env.window()

    def choose(theme):
        window.click("Project: Look")
        window.click("Settings")
        window.click("Theme", "Combobox")
        window.click(theme)
        window.wait(lambda: window.all("Theme", "Combobox")[0]["accessibleValue"] == theme)
        window.key(window.ESCAPE)

    window.shows("One", "Button")
    original = window.dark()
    choose("Dark")
    window.wait(window.dark)
    time.sleep(0.3)
    window.process.kill()
    window = env.window()
    window.wait(window.dark)
    choose("Light")
    window.wait(lambda: not window.dark())
    choose("Same as Windows")
    window.wait(lambda: window.dark() == original)


@case
def window_remove_open_project(env):
    """desktop-app / Projects: removing the open project leads to the start screen and back.

    Steps: choose "Remove this project from Shive" in the project menu, then Undo.
    Expected: the start screen without the project, then its board again.
    """
    plan(env.agent(env.folder("Only")), "Kept")
    window = env.window()
    window.click("Project: Only")
    window.click("Remove this project from Shive")
    window.shows("Choose a project or connect an agent")
    window.hides("Only", "Button")
    window.click("Undo")
    window.shows("Kept", "Button", within="To do")


@case
def window_card_menu(env):
    """desktop-app / Menus: the card menu works with the mouse and with the keyboard alone.

    Steps: right-click a card and choose a column, then an area. Tab to the card, open the menu
    with the menu key and leave it with Esc; open it again, press Down twice and Enter; once more
    with Up, which is the last row, and Enter.
    Expected: the card moves, changes its area, stays, moves and is deleted; the menu closes
    every time.
    """
    agent = env.agent(env.folder("Menu"))
    [task] = plan(agent, "Card")
    plan(agent, "Other", area="ui")
    window = env.window()
    window.click("Card", button="Right")
    window.click("To review", "Button")
    window.shows("Card", "Button", within="To review")
    window.hides("Delete task")

    window.click("Card", button="Right")
    window.tool("click_element", elementHandle=window.all("ui", "Button")[-1]["handle"])
    window.wait(lambda: "[ui] Card" in agent.call("get_task", id=task))
    window.hides("Delete task")

    def by_keyboard(*keys):
        # The card is the only one behind the field and "Other".
        window.click("New task", "TextInput")
        for key in (window.TAB, window.TAB, window.MENU):
            window.key(key)
        window.shows("Delete task")
        for key in keys:
            window.key(key)
        window.hides("Delete task")

    by_keyboard(window.ESCAPE)
    window.shows("Card", "Button", within="To review")
    by_keyboard(window.DOWN, window.DOWN, window.RETURN)
    window.shows("Card", "Button", within="In progress")
    by_keyboard(window.UP, window.RETURN)
    window.hides("Card", "Button")
    window.wait(lambda: "no task" in agent.refused("get_task", id=task))


@case
def window_long_menu(env):
    """desktop-app / Menus: a menu that is taller than the window scrolls with the keyboard.

    Steps: with 30 areas open the menu of a card and press Up, then Down.
    Expected: the last row and then the first one are inside the window.
    """
    agent = env.agent(env.folder("Long"))
    plan(agent, "Card")
    for number in range(29):
        plan(agent, "Filler", area=f"area {number}")
    window = env.window()
    window.click("Card", button="Right")

    def visible(label):
        # Rows that are scrolled out of the menu are not reported at all.
        rows = window.all(label, "Button")
        return any(0 <= row["absolutePosition"]["y"] <= 780 - row["size"]["height"] for row in rows)

    window.key(window.UP)
    window.wait(lambda: visible("Delete task"))
    window.key(window.DOWN)
    window.wait(lambda: visible("To do") and not visible("Delete task"))


@case
def window_title_bar(env):
    """desktop-app / Window frame: the top bar maximizes, restores and closes the window.

    Steps: click Maximize, then Restore; double-click the empty part of the bar twice; type a
    description and click the close button.
    Expected: the window changes its state each time, ends with exit code 0 and keeps the text.
    """
    agent = env.agent(env.folder("Bar"))
    [task] = plan(agent, "Open end")
    window = env.window()
    window.click("Maximize")
    window.click("Restore")
    window.shows("Maximize")
    for state in ("Restore", "Maximize"):
        window.tool("click_element", elementHandle=window.grip(), action="DoubleClick")
        window.shows(state)
    window.click("Open end")
    window.type("Description", "half a thought")
    try:
        window.click("Close window")
    except OSError:
        pass  # The process may end before it answers.
    assert window.process.wait(timeout=5) == 0
    assert "half a thought" in agent.call("get_task", id=task)


@case
def visible_window_frame(env):
    """desktop-app / Window frame: Windows still moves, snaps and resizes the window without a frame.

    Steps: open a real window; compare its area with the area the app draws; maximize it from
    outside, as Win+Up does; restore it with the button; drag the top bar.
    Expected: the app draws the whole window and shows its state; maximized it leaves the task
    bar free; the drag is left to Windows, which brings snapping along.
    """
    plan(env.agent(env.folder("Frame")), "One")
    window = env.window(visible=True)
    frame = Frame(window.process)
    outer, inner = frame.outer(), frame.inner()
    assert (outer[2] - outer[0], outer[3] - outer[1]) == (inner[2], inner[3]), (outer, inner)
    assert frame.style() & 0x00070000 == 0x00070000, "resizable, with minimize and maximize"
    frame.maximize()
    window.shows("Restore")
    left, top, right, bottom = frame.work_area()
    assert frame.inner()[2:] == (right - left, bottom - top), (frame.inner(), frame.work_area())
    window.click("Restore")
    window.wait(lambda: frame.outer() == outer)
    assert frame.drag(620, 26), "dragging the top bar moves the window"


@case
def visible_window_minimize(env):
    """desktop-app / Window frame: the minimize button hides the window until the owner wants it back.

    Steps: open a real window and click Minimize with messages of Windows, as only they lead to
    the fault that was reported; restore it from outside, as a click on the task bar does; do both
    five times, and again while the window is maximized.
    Expected: Windows reports it as minimized each time, and it returns with its old size.
    """
    plan(env.agent(env.folder("Small")), "One")
    window = env.window(visible=True)
    window.shows("One", "Button")
    frame = Frame(window.process)
    for state in ("Maximize", "Restore"):
        window.shows(state)
        before = frame.outer()
        for _ in range(5):
            frame.click(frame.inner()[2] - 115, 26)  # Minimize is the first of three buttons.
            window.wait(frame.minimized, seconds=2)
            frame.restore()
            window.wait(lambda: not frame.minimized() and frame.outer() == before)
        window.shows("One", "Button")
        if state == "Maximize":
            window.click("Maximize")
