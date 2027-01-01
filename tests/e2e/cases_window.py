"""Scenarios played by the owner in the window, mostly together with an agent."""

import ctypes
import os
import re
import shutil
import sqlite3
import subprocess
import time

from cases_mcp import by_hand, files, plan, repository, share
from harness import BIN, GUI, Frame, ToolError, case, close_window, cpu_seconds, folder_dialogs, memory_mb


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

    Steps: add two tasks in a row with the keyboard; an agent finishes the first; open it and accept.
    Expected: the agent sees both in order; the card moves to review and then to done by itself;
    afterwards the agent can no longer change the outcome.
    """
    agent = env.agent(env.folder("Plan"))
    agent.call("add_note", text="hello")
    window = env.window()
    window.write_task("First")
    window.write_task("Second")
    window.shows("Second", "Button", within="To do")
    window.wait(lambda: "=== Next ===\n#1 [general] First\n#2 [general] Second" in agent.call("brief"))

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
    window.wait(lambda: f"=== Next ===\n#{task} [core] Fix me (sent back, notes: 1)" in agent.call("brief"))
    text = agent.call("start_task", id=task)
    assert "owner: Use the old format" in text and "Attempt one." in text, text


@case
def window_ready_at_once(env):
    """desktop-app / Mark of tasks that came back, board / Ready for agents: what is in To do is ready.

    Steps: add a task with the keyboard; send a finished one back; let an agent start both.
    Expected: agents see both without a further click, nothing offers to hand them over; the card of the
    returned one shows a yellow triangle until an agent starts it.
    """
    agent = env.agent(env.folder("Ready"))
    [first] = plan(agent, "Long")
    agent.call("finish_task", id=first, summary="First try.")
    window = env.window()
    window.write_task("Typed")
    window.wait(lambda: "Typed" in agent.call("brief"))
    window.click("Long")
    window.click("Send back")
    window.shows("An agent has already worked on this", within="To do")
    window.wait(lambda: f"#{first} [core] Long (sent back)" in agent.call("brief"))
    assert not window.all("Hand over to agent") and not window.all("Not handed over yet")
    agent.call("start_task", id=first)
    agent.call("start_task", id=first + 1)
    window.shows("Long", "Button", within="In progress")
    window.shows("Typed", "Button", within="In progress")
    window.hides("An agent has already worked on this")


@case
def window_sort(env):
    """desktop-app / Sorting a column: one click orders the cards by what needs somebody first.

    Steps: fill To do with every priority, one returned and an older one, and To review with a question
    among results; choose an area; sort both columns from the menu of their names, undo one of them; sort
    twice; drag a card; look for a menu on the names of an empty column.
    Expected: To do has the returned task first, then urgent before normal before whenever, equal ones by age, also
    those the area hides; To review begins with the question; Undo restores the order of before; afterwards
    cards still move by hand; agents see the same order; an empty column has no menu.
    """
    agent = env.agent(env.folder("Sort"))
    levels = [("Later", "whenever"), ("Older", "normal"), ("Newer", "normal"), ("Now", "urgent"), ("Back", "whenever")]
    agent.call("add_tasks", tasks=[{"title": t, "body": "", "area": "x", "priority": p} for t, p in levels])
    later, older, newer, now, back = range(1, 6)
    agent.call("update_task", id=newer, before=older)
    result, asked = plan(agent, "Result", "Asked", area="y")
    agent.call("finish_task", id=result, summary="There.")
    agent.call("ask_owner", id=asked, proposal="P", questions=[{"question": "Sure?", "options": ["Yes", "No"]}])
    agent.call("finish_task", id=back, summary="First try.")
    window = env.window()
    window.click("Back", button="Right")
    window.click("To do", "Button")
    window.shows("Back", "Button", within="To do")
    window.drag("Back", window.span(window.all("To do", "List")[0])[0] + 60, 700)

    def order(column, *titles):
        shown = lambda: sorted((e["absolutePosition"]["y"], t) for t in titles for e in window.all(t, "Button", within=column))
        window.wait(lambda: [t for _, t in shown()] == list(titles))

    before = ("Later", "Newer", "Older", "Now", "Back")
    after = ("Back", "Now", "Older", "Newer", "Later")
    order("To do", *before)
    window.click("y")
    window.hides("Later", "Button")
    order("To review", "Result", "Asked")
    window.column_menu("To review", "Sort")
    order("To review", "Asked", "Result")
    assert not window.all("Column menu: To do") and not window.all("Column menu: Done"), "nothing to sort"
    window.click("All")
    window.column_menu("To do", "Sort")
    order("To do", *after)
    window.click("Undo")
    order("To do", *before)
    window.column_menu("To do", "Sort")
    order("To do", *after)
    window.hides("Column sorted \u00d72")
    top = window.all("Back", "Button")[0]["absolutePosition"]
    window.drag("Later", top["x"] + 40, top["y"] + 5)
    order("To do", "Later", "Back", "Now", "Older", "Newer")
    text = lambda: agent.call("brief").split("=== Next ===\n")[1]
    window.wait(lambda: text().index("Older") < text().index("Newer"))


@case
def window_standing_note(env):
    """desktop-app / Standing notes: a project note is binding for every agent.

    Steps: type a note in the settings of the project and save it with Ctrl+Enter.
    Expected: brief of an agent and the first task that another one starts contain it as an owner note.
    """
    folder = env.folder("Rules")
    agent = env.agent(folder)
    [task] = plan(agent, "Any")
    window = env.window()
    window.shows("Choose a task to see it here.")
    window.project_settings("Rules").type("New note", "No new dependencies")
    window.shortcut(window.RETURN)
    window.wait(lambda: "binding) ===\n- No new dependencies" in agent.call("brief"))
    assert "- No new dependencies" in env.agent(folder).call("start_task", id=task)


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
    order = f"=== Next ===\n#{third} [core] Three\n#{first} [core] One\n#{second} [core] Two"
    window.wait(lambda: order in agent.call("brief"))
    [column] = window.all("In progress", "List")
    window.drag("One", window.span(column)[0] + 50, 300)
    window.shows("One", "Button", within="In progress")
    window.wait(lambda: f"=== In progress ===\n#{first} [core] One" in agent.call("brief"))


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
def window_drag_smooth(env):
    """desktop-app / Dragging: from the first moment the card moves with the pointer, without jumps.

    Steps: again and again drag a card steadily by 30 px, which leaves it in its place, and look
    where it is on the way.
    Expected: it is never farther away than the pointer, also when the last drag has just ended,
    and it is seen close to its place too. A card that sticks to its place first and then jumps to
    the pointer is never seen in between.
    """
    agent = env.agent(env.folder("Smooth"))
    plan(agent, "One", "Two")
    window = env.window()
    window.shows("One", "Button")
    time.sleep(0.5)
    card = window.all("One", "Button")[0]
    x, y = (card["absolutePosition"][axis] + card["size"][size] / 2 for axis, size in (("x", "width"), ("y", "height")))
    ways = []
    for _ in range(10):
        way = []
        for _ in window.dragging("One", x, y + 30):
            for handle in window.held():
                try:
                    held = window.tool("get_element_properties", elementHandle=handle)
                except ToolError:
                    continue  # It has just landed.
                way.append(round(held["absolutePosition"]["y"] - card["absolutePosition"]["y"]))
        window.wait(lambda: not window.held())
        ways.append(way)
    assert any(ways), "the card was never seen in the hand"
    assert all(0 <= offset <= 30 for way in ways for offset in way), ways
    # On its way back it glides, so only the way there counts.
    there = [way[: way.index(max(way)) + 1] for way in ways if way]
    between = [way for way in there if any(3 <= offset <= 12 for offset in way[:-1])]
    assert len(between) > len(ways) / 2, ways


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


def notes_of(agent, task):
    """The notes of a task in the order an agent reads them."""
    return re.findall(r"^- (\w+: .*)", agent.call("get_task", id=task).split("=== Notes ===\n")[1], re.M)


@case
def window_edit_notes(env):
    """desktop-app / Changing notes: a note is edited in place and keeps its author.

    Steps: correct the first of two notes; while typing in it again let the agent add a third;
    click the other card; correct the note of the agent; empty a note.
    Expected: every text is saved to its own note, the order and the authors stay; an emptied
    note gets its text back.
    """
    agent = env.agent(env.folder("Notes"))
    task, _ = plan(agent, "Task", "Other")
    window = env.window()
    window.click("Task")
    for text in ("One", "Two"):
        window.type("New note", text)
        window.shortcut(window.RETURN)
        window.wait(lambda: text in agent.call("get_task", id=task))

    def fields(count):
        return window.wait(lambda: (found := window.all("Note", "TextInput")) and len(found) == count and found)

    def append(place, count, text):
        window.tool("click_element", elementHandle=fields(count)[place]["handle"])
        window.key(window.END)
        for character in text:
            window.key(character)

    append(0, 2, "!")
    window.shortcut(window.RETURN)
    window.wait(lambda: notes_of(agent, task) == ["owner: One!", "owner: Two"])
    append(0, 2, "?")
    agent.call("add_note", task=task, text="Mine")
    fields(3)
    window.key("?")
    window.click("Other")
    window.wait(lambda: notes_of(agent, task) == ["owner: One!??", "owner: Two", "agent: Mine"])
    window.click("Task")
    append(2, 3, "d")
    window.click("Other")
    window.wait(lambda: notes_of(agent, task) == ["owner: One!??", "owner: Two", "agent: Mined"])
    window.click("Task")
    window.tool("click_element", elementHandle=fields(3)[1]["handle"])
    window.shortcut("a")
    window.key("\u0008")
    window.click("Other")
    window.click("Task")
    window.wait(lambda: [f["accessibleValue"] for f in fields(3)] == ["One!??", "Two", "Mined"])


@case
def window_move_notes(env):
    """desktop-app / Changing notes, board / Order of notes: notes are dragged and moved with the menu.

    Steps: drag the last of three notes, of different heights, to the top; drag it out of the list;
    move it down with the menu of its handle; delete a note, move another one and undo; add a note.
    Expected: agents read the notes in the order shown; a note dropped outside goes back; the
    deleted one returns to its place; the new one is last.
    """
    agent = env.agent(env.folder("Order"))
    [task] = plan(agent, "Task")
    for text in ("One", "Two\nis\nlonger", "Three"):
        agent.call("add_note", task=task, text=text)
    window = env.window()
    window.click("Task")

    def order(*names):
        shown = lambda: [f["accessibleValue"].split()[0] for f in window.all("Note", "TextInput")]
        window.wait(lambda: shown() == list(names))
        stored = lambda: [note.split()[1] for note in notes_of(agent, task)]
        window.wait(lambda: stored() == list(names))

    def handle(place):
        return window.wait(lambda: (found := window.all("Move note", "Button")) and len(found) > place and found[place])

    def drag(place, x, y):
        window.tool("drag_element", elementHandle=handle(place)["handle"], target={"x": x, "y": y})
        window.wait(lambda: not window.find(matchElementId="NoteList::held"))

    order("One", "Two", "Three")
    first = handle(0)["absolutePosition"]
    drag(2, first["x"], first["y"] + 5)
    order("Three", "One", "Two")
    drag(0, 300, 400)
    order("Three", "One", "Two")
    first = handle(0)["absolutePosition"]
    drag(0, first["x"], handle(2)["absolutePosition"]["y"] + 60)  # A little below the list.
    order("One", "Two", "Three")
    window.tool("click_element", elementHandle=handle(2)["handle"])
    window.hides("Move down", "Button")
    window.click("Move up")
    order("One", "Three", "Two")

    window.tool("click_element", elementHandle=window.all("Delete note", "Button")[1]["handle"])
    order("One", "Two")
    window.tool("click_element", elementHandle=handle(0)["handle"])
    window.click("Move down")
    order("Two", "One")
    window.click("Undo")
    order("Two", "Three", "One")
    window.type("New note", "Four")
    window.shortcut(window.RETURN)
    order("Two", "Three", "One", "Four")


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
    window.click("New task")
    window.shows("Untitled", "Button", within="To do")
    for character in "Menu" + window.RETURN:
        window.key(character)
    window.wait(lambda: "[ui] Menu" in agent.call("brief"))
    window.click("All")
    window.shows("Engine", "Button")
    window.shortcut("f")
    for character in "ŻÓŁTY":
        window.key(character)
    window.hides("Engine", "Button")
    window.shows("Żółty przycisk", "Button")


@case
def window_draft(env):
    """desktop-app / Adding a task, board / Drafts: an empty task opens at once and is the owner's until it has a title.

    Steps: with a task open and a search that matches nothing click "New task"; type a note, then a
    title in two parts around Esc; press "New task" and leave the empty draft by another card, by
    Esc, and by closing the window.
    Expected: the cursor is in the title; agents neither see nor start the draft, although it has a
    note, until it has a title; the empty drafts are gone, the other tasks stay.
    """
    agent = env.agent(env.folder("Draft"))
    plan(agent, "Old")
    window = env.window()
    window.click("Old")
    window.type("Search", "zzz")
    window.hides("Old", "Button")
    window.click("New task")
    window.shows("Untitled", "Button", within="To do")
    window.type("New note", "Think of the budget")
    window.shortcut(window.RETURN)
    window.wait(lambda: "Think of the budget" in agent.call("get_task", id=2))
    assert "#2" not in agent.call("brief") and agent.call("search", query="budget") == "Nothing found."
    assert "still writing it" in agent.refused("start_task", id=2)
    window.type("Title", "Wrong")
    window.key(window.ESCAPE)
    window.type("Title", "Right" + window.RETURN)
    window.wait(lambda: "Right" in agent.call("get_task", id=2))
    window.wait(lambda: "#2 [general] Right" in agent.call("brief"))
    window.click("Search", "TextInput")
    for _ in "zzz":
        window.key("\b")
    window.shows("Old", "Button")

    def deleted(task):
        return "no task" in agent.refused("get_task", id=task)

    window.click("New task")
    window.shows("Untitled", "Button")
    window.click("Old")
    window.hides("Untitled", "Button")
    window.wait(lambda: deleted(3))
    window.shortcut("n")
    window.shows("Untitled", "Button")
    window.key(window.ESCAPE)
    window.key(window.ESCAPE)
    window.hides("Untitled", "Button")
    window.wait(lambda: deleted(4))
    window.click("New task")
    window.shows("Untitled", "Button")
    try:
        window.click("Close window")
    except OSError:
        pass  # The process may end before it answers.
    assert window.process.wait(timeout=5) == 0
    assert deleted(5)
    queue = agent.call("brief").split("=== Next ===\n")[1]
    assert "Old" in queue and "Right" in queue, queue


@case
def window_new_card(env):
    """desktop-app / New cards are animated: a new card moves into the column, and the owner sees it.

    Steps: delete the first task and undo it; then add one to a column that is longer than the window.
    Expected: the cards below glide down by one place; the column scrolls to the card of the owner.
    """
    agent = env.agent(env.folder("Grow"))
    plan(agent, *[f"Task {number}" for number in range(1, 13)])
    window = env.window(SLINT_SLOW_ANIMATIONS="8")
    before = window.wait(lambda: window.top("Task 1"))
    window.click("Task 1", button="Right")
    window.click("Delete task", "Button")
    window.wait(lambda: window.top("Task 2") == before)
    window.click("Undo")
    seen, deadline = [], time.time() + 6
    while time.time() < deadline and before + 88 not in seen:
        seen.append(window.top("Task 2"))
    assert any(top and before < top < before + 88 for top in seen), f"the card glides: {seen}"
    assert seen[-1] == before + 88 and window.top("Task 1") == before, seen

    assert window.top("Task 12") is None
    window.click("New task")
    window.wait(lambda: (window.top("Untitled") or 9999) + 80 <= 780)
    window.shows("Task 12", "Button")


def type_name(window, name):
    """Types into the field for the name of an area, which has the cursor and its text selected."""
    window.shows("Name of the area", "TextInput")
    for character in name + window.RETURN:
        window.key(character)
    window.hides("Name of the area", "TextInput")


@case
def window_areas(env):
    """desktop-app / Managing areas, Choosing an area: areas are added, chosen, renamed and removed.

    Steps: add an area, cancel another one with Esc; press "+" while a name is typed; give it to a task in the panel; add a digest;
    choose the area, rename it while an agent adds a task in a new one; try the name of another
    area; empty the old one, remove it and undo.
    Expected: agents know the area at once; the task, its digest and the filter follow the new name;
    the name is typed in the chip itself, whatever agents add meanwhile; the taken name is refused
    with a message; only the empty area offers to be removed.
    """
    agent = env.agent(env.folder("Areas"))
    [task] = plan(agent, "Card")
    window = env.window()
    window.click("Add area")
    type_name(window, "Mobile App")
    window.shows("mobile app", "Button")
    window.wait(lambda: "mobile app (0 open, 0 finished)" in agent.call("brief"))
    window.click("Add area")
    for character in "x" + window.ESCAPE:
        window.key(character)
    window.hides("Name of the area", "TextInput")
    window.hides("x", "Button")
    window.click("Add area")
    window.key("y")
    window.click("Add area")
    window.shows("y", "Button")
    window.shows("Name of the area", "TextInput")
    window.key(window.ESCAPE)
    window.click("y", button="Right")
    window.click("Remove area")
    window.click("Close", "Button")
    window.hides("Area removed")

    window.click("Card")
    window.click("Area", "Combobox")
    window.wait(lambda: len(window.all("mobile app", "Button")) == 2)
    window.tool("click_element", elementHandle=window.all("mobile app", "Button")[-1]["handle"])
    window.wait(lambda: "[mobile app] Card" in agent.call("get_task", id=task))
    window.wait(lambda: window.all("Area", "Combobox")[0]["accessibleValue"] == "mobile app")
    agent.call("write_digest", area="mobile app", text="All about it.")

    window.key(window.ESCAPE)
    window.click("mobile app")
    window.click("mobile app", button="Right")
    window.shows("Rename")
    window.hides("Remove area")
    left, right = window.span(window.all("mobile app", "Button")[0])
    window.click("Rename")

    def typed():
        return window.span(window.wait(lambda: window.all("Name of the area", "TextInput")[0]))

    assert left < typed()[0] and typed()[1] <= right, "the name is edited in its chip"
    window.hides("mobile app", "Button")
    window.key("P")
    plan(agent, "Elsewhere", area="aaa")
    window.shows("aaa", "Button")
    window.wait(lambda: typed()[0] > window.span(window.all("aaa", "Button")[0])[1])
    for character in "hone" + window.RETURN:
        window.key(character)
    window.shows("phone", "Button")
    window.hides("mobile app", "Button")
    window.shows("Card", "Button")
    window.hides("Elsewhere", "Button")
    window.wait(lambda: "phone (1 open, 0 finished): All about it." in agent.call("brief"))

    window.click("phone", button="Right")
    window.click("Rename")
    type_name(window, "CORE")
    window.shows("This area already exists")
    window.shows("phone", "Button")

    window.click("core", button="Right")
    window.click("Remove area")
    window.hides("core", "Button")
    window.wait(lambda: "core" not in agent.call("brief"))
    window.click("Undo")
    window.shows("core", "Button")
    window.wait(lambda: "core (0 open" in agent.call("brief"))


@case
def window_many_areas(env):
    """desktop-app / Many areas: areas that do not fit are reached by a list, and the chosen one is in view.

    Steps: with two areas look for the list; with 30 areas open it and choose the last one; add one.
    Expected: the list is offered only when it is needed; the area is chosen and between the menu
    of the project and the search, and so is the field for the name of the new one.
    """
    agent = env.agent(env.folder("Many"))
    plan(agent, "First", area="area 00")
    plan(agent, "Last", area="zone")
    window = env.window()
    window.shows("zone", "Button")
    window.hides("All areas")
    agent.call("add_tasks", tasks=[{"title": f"T{n}", "body": "B", "area": f"area {n:02}"} for n in range(1, 29)])
    window.click("All areas")
    window.key(window.UP)
    window.key(window.RETURN)
    window.hides("First", "Button")
    window.shows("Last", "Button", within="To do")
    search = window.all("Search", "TextInput")[0]["absolutePosition"]["x"]
    window.wait(lambda: any(100 < window.span(chip)[0] and window.span(chip)[1] < search for chip in window.all("zone", "Button")))

    window.click("Add area")
    left, right = window.span(window.wait(lambda: window.all("Name of the area", "TextInput")[0]))
    window.wait(lambda: 100 < left and right < search)


@case
def window_archive(env):
    """desktop-app / Archived tasks, board / Archive: accepted tasks leave the board by click and after a day.

    Steps: archive one of three accepted tasks in the panel, undo, archive it with its menu; make the
    second one almost 24 hours old; open it from the archive and bring it back; send the first one
    back from the archive.
    Expected: the board does not show archived tasks, agents still read their outcomes; the second
    task goes by itself while the window is idle, the third stays; what is brought back stays.
    """
    agent = env.agent(env.folder("Old"))
    tasks = plan(agent, "One", "Two", "Three")
    for task in tasks:
        agent.call("finish_task", id=task, summary=f"Result {task}.")
    window = env.window()
    for title in ("One", "Two", "Three"):
        window.click(title)
        window.hides("Archive")
        window.click("Accept")
        window.shows(title, "Button", within="Done")
    before = agent.call("brief")

    window.click("One")
    window.click("Archive")
    window.hides("One", "Button")
    window.hides("Outcome")
    window.click("Undo")
    window.shows("One", "Button", within="Done")
    window.click("One", button="Right")
    window.click("Archive")
    window.hides("One", "Button")

    board = sqlite3.connect(env.home / "shive.db")
    board.execute("UPDATE task SET done_at = unixepoch() - 86397 WHERE id = ?", [tasks[1]])
    board.commit()
    board.close()
    window.hides("Two", "Button")
    window.shows("Three", "Button", within="Done")
    assert agent.call("brief") == before

    def open_archive():
        window.click("Project: Old")
        window.click("Archived tasks")
        window.shows("Archived tasks", "Groupbox")

    open_archive()
    tops = [window.wait(lambda: window.top(title)) for title in ("Two", "One")]
    assert tops == sorted(tops), "the latest comes first"
    window.click("Two")
    window.hides("Archived tasks", "Groupbox")
    window.shows("Outcome")
    window.hides("Two", "Button")
    window.click("Bring back")
    window.shows("Two", "Button", within="Done")
    time.sleep(1.5)
    window.shows("Two", "Button", within="Done")
    open_archive()
    window.wait(lambda: len(window.all("Two", "Button")) == 1)  # The card on the board behind it.
    window.click("One")
    window.click("Send back")
    window.shows("One", "Button", within="To do")
    open_archive()
    window.shows("Nothing here yet. Accepted tasks move here after 24 hours.")


@case
def window_archive_all(env):
    """desktop-app / Clearing Done: everything shown in Done goes to the archive at once and comes back at once.

    Steps: look for a menu of the empty Done; accept three tasks of two areas; type a description and
    click below the cards; choose an area and archive all from the menu of the name, undo; right-click
    below the cards; archive all without an area, undo; do it with the keyboard from the menu of a card.
    Expected: only Done offers it, only with cards and with the left button; the click saves the text; with an area the
    other one stays; the panel closes with its task; one Undo restores the column as it was; agents
    see no difference.
    """
    agent = env.agent(env.folder("Clear"))
    tasks = plan(agent, "One", "Two") + plan(agent, "Three", area="ui")
    for task in tasks:
        agent.call("finish_task", id=task, summary=f"Result {task}.")
    window = env.window()
    titles = ("One", "Two", "Three")

    def undo():
        window.click("Undo")
        window.wait(lambda: order() == before)
        window.hides("Undo")

    def order():
        return sorted((e["absolutePosition"]["y"], t) for t in titles for e in window.all(t, "Button", within="Done"))

    window.shows("One", "Button")
    assert not window.all("Column menu: Done")
    window.click("Column menu: To review")
    window.shows("Sort", "Button")
    assert not window.all("Archive all")
    window.key(window.ESCAPE)
    window.hides("Sort", "Button")
    for title in titles:
        window.click(title)
        window.click("Accept")
        window.shows(title, "Button", within="Done")
    before, known = window.wait(lambda: len(order()) == 3 and order()), agent.call("brief")

    window.type("Description", "typed")
    window.click("Done", "List")
    window.wait(lambda: "typed" in agent.call("get_task", id=tasks[2]))

    window.click("One")
    window.shows("Outcome")
    window.click("core")
    window.column_menu("Done", "Archive all")
    window.hides("One", "Button")
    window.hides("Outcome")
    window.click("All")
    window.shows("Three", "Button", within="Done")
    assert not window.all("One", "Button") and not window.all("Two", "Button")
    undo()

    window.click("Done", "List", button="Right")
    time.sleep(0.4)
    assert not window.all("Archive all")
    window.column_menu("Done", "Archive all")
    window.wait(lambda: not order())
    window.click("Project: Clear")
    window.click("Archived tasks")
    archive = window.inside("Archived tasks")
    for title in titles:
        archive.shows(title, "Button")
    archive.click("Close")
    assert agent.call("brief") == known
    undo()

    # Behind the search come three window buttons, the name of the column and the first card.
    window.click("Search", "TextInput")
    for key in [window.TAB] * 6 + [window.MENU]:
        window.key(key)
    window.shows("Archive all")
    for key in (window.UP, window.UP, window.RETURN):
        window.key(key)
    window.wait(lambda: not order())
    undo()


@case
def window_storage_failure(env):
    """desktop-app / Failures: a write that fails is reported and can be repeated.

    Steps: lock the board file from outside, add a task, wait for the message, unlock, try again.
    Expected: a message with "Try again" appears; afterwards one empty task is on the board, and the
    window goes on showing changes.
    """
    agent = env.agent(env.folder("Lock"))
    plan(agent, "Existing")
    window = env.window()
    lock = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    lock.execute("BEGIN IMMEDIATE")
    window.click("New task")
    window.shows("Problem with the board file")
    lock.execute("ROLLBACK")
    lock.close()
    window.click("Try again")
    window.shows("Untitled", "Button", within="To do")
    assert len(window.all("Untitled", "Button")) == 1
    window.click("Untitled")
    for character in "Late" + window.RETURN:
        window.key(character)
    window.wait(lambda: "Late" in agent.call("brief"))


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

    Steps: type a description in a real window and close it from outside, as Alt+F4 does; do the same
    in the large view.
    Expected: each time the process ends and the description is on the board.
    """
    agent = env.agent(env.folder("Close"))
    [task] = plan(agent, "Open end")
    for text, large in (("half a thought", False), ("another half", True)):
        window = env.window(visible=True)
        window.click("Open end")
        if large:
            window.click("Open large view")
        (window.inside(f"Task #{task}") if large else window).type("Description", text)
        close_window(window.process)
        assert window.process.wait(timeout=5) == 0
        assert text in agent.call("get_task", id=task)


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

    Steps: with two projects close the open one; let an agent add a third; restart; take one off
    the list; undo; open it.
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
    remove = min(window.all("Take off the list, tasks stay", "Button"), key=lambda e: abs(e["absolutePosition"]["y"] - top("Alpha")))
    window.tool("click_element", elementHandle=remove["handle"])
    window.hides("Alpha", "Button")
    assert window.all("Taken off the list")[0]["accessibleDescription"] == "Alpha – its tasks stay."
    assert agent.call("brief") == before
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
    for _ in range(3):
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
def window_hide_project(env):
    """desktop-app / Projects: a project is taken off the lists, keeps its tasks and comes back by Undo.

    Steps: with three projects open the list beside the menu and press the x of one; then the x of
    another in the same list; undo one; let an agent work on the other; restart on the start screen.
    Expected: the menu stays open; the open project has no x; the project an agent works on stays
    off the list, also after the restart, and has its new task; the other one is back.
    """
    agents = {name: env.agent(env.folder(name)) for name in ("Alpha", "Beta", "Gamma")}
    for name, agent in agents.items():
        plan(agent, f"In {name}")
    window = env.window()
    window.click("Project: Gamma")
    window.click("Recent projects")
    window.shows("Alpha", "Button")
    window.wait(lambda: len(window.all("Take off the list, tasks stay", "Button")) == 2)

    def press(name):
        row = window.all(name, "Button")[0]["absolutePosition"]["y"]
        cross = min(window.all("Take off the list, tasks stay", "Button"), key=lambda e: abs(e["absolutePosition"]["y"] - row))
        window.tool("click_element", elementHandle=cross["handle"])
        window.hides(name, "Button")

    press("Alpha")
    window.shows("Settings", "Button")
    window.shows("Beta", "Button")
    window.shows("Gamma", "Button")
    press("Beta")
    window.hides("Take off the list, tasks stay")
    window.key(window.ESCAPE)
    window.hides("Settings", "Button")
    plan(agents["Alpha"], "More")
    undo = max(window.all("Undo", "Button"), key=lambda e: e["absolutePosition"]["y"])
    window.tool("click_element", elementHandle=undo["handle"])
    window.click("Project: Gamma")
    window.click("Recent projects")
    window.shows("Beta", "Button")
    window.hides("Alpha", "Button")
    window.click("Close project")
    window.shows("Recent projects", "List")
    time.sleep(0.3)
    window.process.kill()
    window = env.window()
    window.shows("Beta", "Button")
    window.hides("Alpha", "Button")
    brief = agents["Alpha"].call("brief")
    assert "In Alpha" in brief and "More" in brief, brief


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
    # Close, Personalization, Danger, Language, Theme, Text size, and round to Language again.
    for _ in range(10):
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
def window_text_size(env):
    """desktop-app / Text size: the owner chooses it in the settings and with the keyboard.

    Steps: choose "Very large"; press Ctrl+Minus while typing a description; go on typing; press Ctrl+0
    and Ctrl+Minus twice in the large view; press Ctrl+Plus five times; restart.
    Expected: the whole interface is 1.3, 1.15, 1, 0.9 and 1.3 times as large; the edit goes on and is
    saved; the smallest and the largest size stay; the window is never smaller than the text needs, and
    after the restart it is as much larger as the text.
    """
    agent = env.agent(env.folder("Size"))
    plan(agent, "One")
    window = env.window()
    window.shows("One", "Button")
    assert window.scale() == (1, (1240, 780))
    place = window.all("One", "Button")[0]["absolutePosition"]
    window.click("Project: Size")
    window.click("Settings")
    assert window.all("Text size", "Combobox")[0]["accessibleValue"] == "Normal"
    window.click("Text size", "Combobox")
    window.click("Very large")
    window.wait(lambda: window.scale() == (1.3, (1326, 780)))
    assert window.all("Text size", "Combobox")[0]["accessibleValue"] == "Very large"
    window.key(window.ESCAPE)
    window.hides("Settings", "Groupbox")

    window.click("One")
    window.type("Description", "")
    window.key(window.END)
    window.key("a")
    window.shortcut("-")
    window.wait(lambda: window.scale()[0] == 1.15)
    window.key("b")
    window.click("Open large view")
    window.wait(lambda: "Do Oneab" in agent.call("get_task", id=1))
    window.shortcut("0")
    window.wait(lambda: window.scale()[0] == 1)
    for _ in range(2):
        window.shortcut("-")
    window.wait(lambda: window.scale()[0] == 0.9)
    for _ in range(5):
        window.shortcut("=")
    window.wait(lambda: window.scale()[0] == 1.3)
    time.sleep(0.3)
    window.process.kill()

    window = env.window()
    window.wait(lambda: window.scale() == (1.3, (1612, 1014)))
    assert window.all("One", "Button")[0]["absolutePosition"] == place


@case
def visible_window_text_size(env):
    """desktop-app / Text size, Room for the text: a real window follows the choice.

    Steps: choose the largest text; click a card and drag another one with messages of Windows; ask for
    the least size; tell the window that it is on a monitor with another scale; choose the normal text;
    maximize; choose the largest one and restart.
    Expected: the pointer meets what is shown; the least size grows and shrinks with the text; the choice
    survives the other monitor; maximized the window keeps its size; after the restart it is on the screen.
    """
    agent = env.agent(env.folder("Real"))
    first, second, third = plan(agent, "One", "Two", "Three")
    window = env.window(visible=True)
    window.shows("One", "Button")
    frame = Frame(window.process)
    windows, _ = window.scale()
    for _ in range(2):
        window.shortcut("+")
    window.wait(lambda: window.scale()[0] > windows)
    scale, size = window.scale()
    assert size[0] >= 1020 * scale - 1 and frame.least() == (round(1020 * scale), round(540 * scale)), (scale, size)

    def middle(label):
        card = window.wait(lambda: window.all(label, "Button")[0])
        left, right = window.span(card)
        return round((left + right) / 2 * scale), round((card["absolutePosition"]["y"] + 20) * scale)

    frame.click(*middle("Two"))
    window.wait(lambda: window.all("Title", "TextInput")[0]["accessibleValue"] == "Two")
    (x, start), (_, end) = middle("Three"), middle("One")
    frame.press(x, [start + (end - 25 - start) * step // 12 for step in range(13)])
    order = f"#{third} [core] Three\n#{first} [core] One\n#{second} [core] Two"
    window.wait(lambda: order in agent.call("brief"))

    frame.come_to_monitor(150)
    time.sleep(0.5)
    assert window.scale()[0] == scale, window.scale()
    frame.come_to_monitor(round(windows * 100))
    window.shortcut("0")
    window.wait(lambda: window.scale()[0] == windows)
    assert frame.least() == (round(1020 * windows), round(540 * windows))
    frame.maximize()
    window.shows("Restore")
    full = window.scale()[1]
    for _ in range(2):
        window.shortcut("+")
    window.wait(lambda: window.scale() == (scale, full))
    time.sleep(0.3)
    window.process.kill()

    window = env.window(visible=True)
    window.wait(lambda: window.scale()[0] == scale)
    frame = Frame(window.process)
    time.sleep(0.3)
    left, top, right, bottom = frame.work_area()
    outer = frame.outer()
    assert left <= outer[0] and top <= outer[1] and outer[2] <= right and outer[3] <= bottom, outer
    return f"{scale} of {windows}, window {outer}"


def documents():
    """The folder for documents, as Windows knows it."""
    path = ctypes.create_unicode_buffer(260)
    ctypes.windll.shell32.SHGetFolderPathW(None, 5, None, 0, path)
    return path.value


@case
def window_create_project(env):
    """desktop-app / Creating a project: a name and Enter are enough, from the menu and from the start screen.

    Steps: with a project open choose "Create project…" in its menu; type a name without clicking and
    press Enter; write a task; close the project and create one from the start screen, in a place that was
    chosen, with the button, whose folder is there already and has a file.
    Expected: the dialog suggests the folder beside the open project and shows the whole path; the new
    folder is empty and its board is open; the existing one keeps its file, and a message says that it
    was there; both are on the list.
    """
    plan(env.agent(env.folder("Before")), "Old")
    other = env.folder("Elsewhere", git=False)
    (other / "Shop").mkdir()
    (other / "Shop" / "plan.txt").write_text("mine")
    window = env.window(SHIVE_CHOOSES=str(other))
    window.click("Project: Before")
    window.click("Create project…")
    dialog = window.inside("Create project")
    dialog.shows(str(env.path))
    dialog.shows("The folder gets the same name.")
    for character in " Brand new":
        window.key(character)
    dialog.shows(f"New folder: {env.path / 'Brand new'}")
    assert not (env.path / "Brand new").exists(), "nothing is made while typing"
    window.key(window.RETURN)
    window.shows("Project: Brand new")
    window.hides("Create project", "Groupbox")
    assert list((env.path / "Brand new").iterdir()) == []
    window.hides("The folder was already there")
    window.write_task("First one")
    assert "First one" in env.agent(env.path / "Brand new").call("brief")

    window.click("Project: Brand new")
    window.click("Close project")
    window.click("Create project…")
    dialog = window.inside("Create project")
    dialog.click("Change…")
    dialog.shows(str(other))
    dialog.type("Name", "shop")
    dialog.click("Create")
    window.shows("Project: Shop")
    window.shows("The folder was already there")
    assert [(f.name, f.read_text()) for f in (other / "Shop").iterdir()] == [("plan.txt", "mine")]
    window.click("Project: Shop")
    window.click("Close project")
    for name in ("Shop", "Brand new", "Before"):
        window.shows(name)


@case
def window_create_first_project(env):
    """desktop-app / Creating a project: without any project the dialog suggests the documents.

    Steps: start with an empty board; choose "Create project…"; press Escape twice after typing.
    Expected: the folder for documents of Windows is shown; the start screen is back, and nothing was made.
    """
    window = env.window()
    window.click("Create project…")
    dialog = window.inside("Create project")
    dialog.shows(documents())
    name = f"shive e2e {time.time()}"
    dialog.type("Name", name)
    dialog.shows(f"New folder: {os.path.join(documents(), name)}")
    window.key(window.ESCAPE)
    window.key(window.ESCAPE)
    window.hides("Create project", "Groupbox")
    window.shows("Open project…", "Button")
    assert not os.path.exists(os.path.join(documents(), name))


@case
def window_create_refused(env):
    """desktop-app / Folders that cannot be created: a message gives the reason, and what was typed stays.

    Steps: try names that Windows forbids; then a good name in a Git repository, below one, in a place
    without the right to write, in the folder of Windows, and in a place that is gone.
    Expected: each time a message in the language of the owner, no folder, the dialog with the name, and
    the keyboard still in it; a good place then works from the same dialog.
    """
    plan(env.agent(env.folder("Taken")), "Old")
    (env.path / "Taken" / "deep").mkdir()
    for name in ("Locked", "Gone", "Good"):
        env.folder(name, git=False)
    user = os.environ["USERNAME"]
    subprocess.run(["icacls", str(env.path / "Locked"), "/deny", f"{user}:(AD)"], check=True, capture_output=True)
    answer = env.path / "answer.txt"
    window = env.window(windows_language="pl-PL", SHIVE_CHOOSES=f"@{answer}")
    window.click("Projekt: Taken")
    window.click("Utwórz projekt…")
    dialog = window.inside("Utwórz projekt")

    def refused(name, reason, place=None):
        if place:
            answer.write_text(str(place), encoding="utf-8")
            dialog.click("Zmień…")
            dialog.shows(str(place))
        before = sorted(env.path.rglob("*"))
        dialog.click("Nazwa", "TextInput")
        window.shortcut("a")
        for character in name + window.RETURN:
            window.key(character)
        toast = window.wait(lambda: [t for t in window.all("Projekt nie powstał") if reason in described(t)])
        assert dialog.all("Nazwa", "TextInput")[0]["accessibleValue"] == name
        assert sorted(env.path.rglob("*")) == before
        return toast

    def described(toast):
        return toast.get("accessibleDescription", "")

    for name in ("CON", "nul.txt", "com1", "kropka.", "a/b", "co?"):
        refused(name, f"Windows nie pozwala na nazwę {name}.")
    refused("Nowy", f"należy do projektu {env.path / 'Taken'}.", env.path / "Taken")
    refused("Nowy", f"należy do projektu {env.path / 'Taken'}.", env.path / "Taken" / "deep")
    refused("Nowy", "(os error 5)", env.path / "Locked")
    windows = os.environ["SystemRoot"]
    answer.write_text(windows, encoding="utf-8")
    dialog.click("Zmień…")
    dialog.shows(windows)
    dialog.click("Utwórz")
    window.shows("Nie dodano folderu")
    assert not os.path.exists(os.path.join(windows, "Nowy"))
    answer.write_text(str(env.path / "Gone"), encoding="utf-8")
    dialog.click("Zmień…")
    dialog.shows(str(env.path / "Gone"))
    (env.path / "Gone").rmdir()
    refused("Nowy", f"Nie ma dostępu do {env.path / 'Gone'}.")
    answer.write_text(str(env.path / "Good"), encoding="utf-8")
    dialog.click("Zmień…")
    dialog.shows(str(env.path / "Good"))
    dialog.click("Utwórz")
    window.shows("Projekt: Nowy")
    assert (env.path / "Good" / "Nowy").is_dir()


@case
def window_delete_project(env):
    """desktop-app / Deleting a project: only the settings offer it, after a question that cannot be answered at once.

    Steps: with one project open and one taken off the lists look into the project menu; open
    "Danger" in the settings; press "Delete…" of the open project; press "Confirm" at once; cancel;
    ask again, wait five seconds and confirm; undo; delete the project that is not on the lists.
    Expected: the menu has no such row; the question names the project and its tasks, is inside the
    window and counts down; before the end nothing happens, and it counts anew the second time;
    then both dialogs are gone and the start screen is shown; Undo brings the board back.
    """
    other = env.agent(env.folder("Other"))
    plan(other, "Old one")
    folder = env.folder("Only")
    agent = env.agent(folder)
    plan(agent, "Kept", "Too")
    window = env.window()
    window.click("Project: Only")
    window.click("Recent projects")
    window.click("Take off the list, tasks stay")
    window.shows("Settings", "Button")
    window.hides("Remove this project from Shive")

    def ask(name):
        window.click("Danger")
        window.shows("Projects", "List")
        row = window.wait(lambda: window.all(name)[-1])["absolutePosition"]["y"]
        button = min(window.all("Delete…", "Button"), key=lambda e: abs(e["absolutePosition"]["y"] - row))
        window.tool("click_element", elementHandle=button["handle"])
        window.shows("Delete this project?", "Groupbox")

    def countdown():
        """Seconds left and the button that shows them. Looks in the order in which they pass."""
        for seconds in range(5, 0, -1):
            if found := window.all(f"Confirm ({seconds})", "Button"):
                return seconds, found[0]["handle"]

    window.click("Settings")
    ask("Only")
    assert len(window.tool("list_windows")["windowHandles"]) == 1
    window.shows(f"{folder} · tasks: 2")
    window.tool("click_element", elementHandle=window.wait(countdown)[1])
    left = window.wait(lambda: (now := countdown()) and now[0] <= 3 and now[0])
    window.shows("Delete this project?", "Groupbox")
    window.click("Cancel")
    window.hides("Delete this project?", "Groupbox")
    window.shows("Settings", "Groupbox")
    assert "Kept" in agent.call("brief")

    ask("Only")
    assert window.wait(countdown)[0] > left
    window.click("Confirm", "Button")
    window.shows("Choose a project or connect an agent")
    window.hides("Settings", "Groupbox")
    window.hides("Delete this project?", "Groupbox")
    window.wait(lambda: "Kept" not in agent.call("brief"))
    undo = max(window.all("Undo", "Button"), key=lambda e: e["absolutePosition"]["y"])
    window.tool("click_element", elementHandle=undo["handle"])
    window.shows("Kept", "Button", within="To do")

    window.click("Project: Only")
    window.click("Settings")
    ask("Other")
    window.click("Confirm", "Button")
    window.shows("Project removed")
    window.shows("Kept", "Button", within="To do")
    window.wait(lambda: "Old one" not in other.call("brief"))


@case
def window_priority(env):
    """desktop-app / Task options, board / Priority: the priority says when, and no card moves because of it.

    Steps: choose Urgent for the last card in the panel, then Whenever for the first one in the card
    menu; drag the first card below the second and back; point at the explanation.
    Expected: the cards carry their marks and stay where the owner puts them; agents take the urgent
    one first and the one for whenever last, wherever it is.
    """
    agent = env.agent(env.folder("Prio"))
    plan(agent, "One", "Two", "Three")
    window = env.window()
    window.shows("Three", "Button")

    def ordered(cards, queue):
        def same():
            tops = [window.top(title) for title in cards]
            lines = agent.call("brief").split("=== Next ===\n")[1].split("\n\n")[0].splitlines()
            return None not in tops and tops == sorted(tops) and [line.split()[2] for line in lines] == queue
        window.wait(same)

    window.click("Three")
    window.click("Priority", "Combobox")
    window.click("Urgent")
    window.shows("Priority: urgent", within="To do")
    ordered(["One", "Two", "Three"], ["Three", "One", "Two"])
    window.click("One", button="Right")
    window.click("Whenever")
    window.shows("Priority: whenever", within="To do")
    ordered(["One", "Two", "Three"], ["Three", "Two", "One"])

    place = window.all("Two", "Button")[0]["absolutePosition"]
    window.drag("One", place["x"] + 40, place["y"] + 75)
    ordered(["Two", "One", "Three"], ["Three", "Two", "One"])
    place = window.all("Two", "Button")[0]["absolutePosition"]
    window.drag("One", place["x"] + 40, place["y"] + 5)
    ordered(["One", "Two", "Three"], ["Three", "Two", "One"])
    assert "(todo, whenever)" in agent.call("get_task", id=1)
    window.click("What is “Priority” for?")
    window.shows(
        "Says when, not where: the card stays in its place.\n\nUrgent – before everything else.\n"
        "Normal – an ordinary task.\nWhenever – small things such as visual bugs, once nothing more "
        "important is left.\n\nAgents take equal ones from top to bottom."
    )



@case
def window_marks(env):
    """desktop-app / Task options: both marks reach the agent, and each one is explained.

    Steps: point at and press the button beside "Remember this"; close the text with Esc; set both
    marks; let an agent start the task; clear "I'm not sure about this" and finish it.
    Expected: the text appears both ways, with no frame around its card; the agent is told to propose and
    to remember; the mark comes off again, so the task can be finished.
    """
    agent = env.agent(env.folder("Marks"))
    [task] = plan(agent, "Idea")
    window = env.window()
    window.click("Idea")
    explanation = (
        "This task matters for later ones. The agent takes care to write down what other agents "
        "will need to know about it."
    )
    info = "What is “Remember this” for?"
    window.hides(explanation)
    window.hover(info)
    # Positions in a tooltip count from the frame that Slint draws behind it. A frame wider than the
    # card would show as a grey plate on both sides of it.
    margin = window.span(window.wait(lambda: window.all(explanation)[0]))[0]
    assert margin <= 12, f"the frame begins {margin} px before the text"
    window.hover("Delete task")
    window.hides(explanation)
    window.click(info)
    window.shows(explanation)
    window.key(window.ESCAPE)
    window.hover("Delete task")
    window.hides(explanation)

    remembered = lambda: board.execute("SELECT remember FROM task").fetchone()[0]
    board = sqlite3.connect(env.home / "shive.db")
    checked = lambda label: window.all(label, "Checkbox")[0].get("accessibleChecked", False)
    for label in ("I'm not sure about this", "Remember this"):
        assert not checked(label)
        window.click(label, "Checkbox")
        window.wait(lambda: checked(label))
    window.wait(lambda: "unsure" in agent.call("brief"))
    window.wait(remembered)
    board.close()
    text = agent.call("start_task", id=task)
    assert "Do not build it" in text and "wants this remembered" in text, text
    window.click("I'm not sure about this", "Checkbox")
    window.wait(lambda: "digest" in agent.call("finish_task", id=task, summary="Built."))
    window.shows("Idea", "Button", within="To review")


@case
def window_answer(env):
    """desktop-app / Answering: the owner answers by click and in own words, and the task goes on.

    Steps: an agent asks two questions; choose an option; type an answer while another agent adds a
    task, save it with Ctrl+Enter; change the first answer; let an agent start the task.
    Expected: the card waits in "To review" with a triangle and without "Accept"; one answer is not
    enough; the typed text survives the update; then the card is on top of "To do" without the
    triangle; the agent reads the last answers, and they can no longer be changed.
    """
    agent = env.agent(env.folder("Answer"))
    task, _ = plan(agent, "Sync", "Other")
    window = env.window()
    window.click("Sync")
    window.shows("Description", "TextInput")
    agent.call("ask_owner", id=task, proposal="A synced folder is simpler.", questions=[
        {"question": "Which way?", "options": ["Folder", "Server"]},
        {"question": "Which format?", "options": ["JSON", "CSV"]},
    ])
    window.shows("Waiting for your answer", within="To review")
    window.shows("JSON", "Button")
    window.hides("Accept")
    window.hides("Send back")
    window.click("Folder")
    window.wait(lambda: "owner: Folder" in agent.call("get_task", id=task))
    assert "waiting for the owner" in agent.refused("start_task", id=task)

    second = max(window.all("Your own answer", "TextInput"), key=lambda e: e["absolutePosition"]["y"])
    window.tool("click_element", elementHandle=second["handle"])
    for character in "TOML ":
        window.key(character)
    plan(agent, "From outside")
    window.shows("From outside", "Button")
    for character in "please":
        window.key(character)
    window.shortcut(window.RETURN)
    window.shows("Sync", "Button", within="To do")
    window.hides("Waiting for your answer")
    assert window.top("Sync") < window.top("Other")

    window.click("Server")
    window.wait(lambda: "owner: Server" in agent.call("get_task", id=task))
    window.shows("An agent has already worked on this", within="To do")
    window.wait(lambda: "Sync" in agent.call("brief"))
    text = agent.call("start_task", id=task)
    assert "- Which way?\n  owner: Server" in text and "- Which format?\n  owner: TOML please" in text, text
    assert "Folder" not in text
    window.shows("Sync", "Button", within="In progress")
    window.hides("Your own answer")
    window.hides("Folder", "Button")


@case
def window_large_view(env):
    """desktop-app / Large view of a task, Messages in front of dialogs: a task is handled in a dialog.

    Steps: open a task with a question in the large view; let the agent add a note; edit the description
    and a note, drag a note to the top; delete one and undo; answer; press Esc; let the agent finish the
    task; open it again, accept it, open it once more, archive it, undo; delete another task there.
    Expected: every action does the same as in the panel; the agent's note appears by itself; "Undo"
    leaves the dialog open; Esc leads back to the panel with the same task; accepting the only result
    closes the dialog, and so does a task that leaves the panel.
    """
    agent = env.agent(env.folder("Large"))
    task, other = plan(agent, "Sync", "Other")
    agent.call("ask_owner", id=task, proposal="Folder", questions=[
        {"question": "Which way?", "options": ["Shared folder", "Server"]},
    ])
    window = env.window()

    def enlarge(title, task):
        window.click(title)
        window.click("Open large view")
        return window.inside(f"Task #{task}")

    def order(*names):
        shown = lambda: [f["accessibleValue"] for f in large.all("Note", "TextInput")]
        window.wait(lambda: shown() == list(names))
        window.wait(lambda: notes_of(agent, task) == [f"agent: {name}" for name in names])

    def undo():
        """The newest message is the lowest one."""
        buttons = window.wait(lambda: window.all("Undo", "Button"))
        newest = max(buttons, key=lambda button: button["absolutePosition"]["y"])
        window.tool("click_element", elementHandle=newest["handle"])

    large = enlarge("Sync", task)
    large.shows("Shared folder", "Button")
    large.hides("Accept")
    large.type("Description", "Both ways")
    agent.call("add_note", task=task, text="Price")
    order("Folder", "Price")
    window.shortcut(window.RETURN)
    window.wait(lambda: "Both ways" in agent.call("get_task", id=task))
    large.click("Note", "TextInput")
    window.key(window.END)
    window.key("s")
    window.shortcut(window.RETURN)
    order("Folders", "Price")

    first, last = large.all("Move note", "Button")
    target = {"x": first["absolutePosition"]["x"], "y": first["absolutePosition"]["y"] + 5}
    large.tool("drag_element", elementHandle=last["handle"], target=target)
    order("Price", "Folders")
    large.click("Delete note")
    order("Folders")
    undo()
    order("Price", "Folders")

    large.click("Server")
    window.wait(lambda: "owner: Server" in agent.call("get_task", id=task))
    window.key(window.ESCAPE)
    window.hides(f"Task #{task}", "Groupbox")
    window.shows("Shared folder", "Button")

    agent.call("start_task", id=task)
    agent.call("finish_task", id=task, summary="It syncs.")
    large = enlarge("Sync", task)
    large.shows("Outcome")
    large.click("Accept")
    window.shows("Sync", "Button", within="Done")
    window.hides(f"Task #{task}", "Groupbox")
    large = enlarge("Sync", task)
    large.click("Archive")
    window.hides(f"Task #{task}", "Groupbox")
    window.hides("Outcome")
    undo()
    window.shows("Sync", "Button", within="Done")

    large = enlarge("Other", other)
    large.click("Delete task")
    window.hides(f"Task #{other}", "Groupbox")
    window.hides("Other", "Button")
    undo()
    window.shows("Other", "Button", within="To do")


@case
def window_large_view_review(env):
    """desktop-app / Going through To review: a decision in the large view opens the next task.

    Steps: with an area chosen open the last of three results in the large view; type a note and
    accept at once; send the next one back; answer the question of the third and correct the answer;
    go on to the last one and accept it; send a task of Done back in the large view; decide in the panel.
    Expected: below the last task it goes on at the top of To review, without what the area hides; the
    note belongs to the task it was typed in; an answered task stays until "Next to review"; after
    the last one the dialog closes and the panel keeps its task; elsewhere a decision moves nothing on.
    """
    agent = env.agent(env.folder("Review"))
    one, asked, two, three, hidden = plan(agent, "One", "Asked", "Two", "Three", "Hidden")
    agent.call("update_task", id=hidden, area="other")
    agent.call("finish_task", id=hidden, summary="Hidden.")
    agent.call("ask_owner", id=asked, proposal="P", questions=[{"question": "Sure?", "options": ["Yes", "No"]}])
    for task in (one, two, three):
        agent.call("finish_task", id=task, summary=f"Result {task}.")
    window = env.window()
    window.click("core")
    window.hides("Hidden", "Button")

    def queue():
        places = {t: window.all(t, "Button", within="To review") for t in ("One", "Asked", "Two", "Three")}
        return [t for t, e in sorted(places.items(), key=lambda p: p[1] and p[1][0]["absolutePosition"]["y"] or 0) if e]

    ids = {"One": one, "Asked": asked, "Two": two, "Three": three}
    window.shows("Three", "Button", within="To review")
    last = queue()[-1]
    if last == "Asked":
        last = queue()[-2]
    window.click(last)
    window.click("Open large view")
    large = window.inside(f"Task #{ids[last]}")
    large.type("New note", "Typed late")
    left = [t for t in queue() if t != last]
    large.click("Accept")
    window.shows(last, "Button", within="Done")
    window.wait(lambda: notes_of(agent, ids[last]) == ["owner: Typed late"])
    decision = "Send back"
    while left:
        now = left.pop(0)
        large = window.inside(f"Task #{ids[now]}")
        if now == "Asked":
            large.click("Yes")
            window.shows("Asked", "Button", within="To do")
            large.click("No")
            window.wait(lambda: "owner: No" in agent.call("get_task", id=asked))
            window.shows(f"Task #{asked}", "Groupbox")
            if left:
                large.click("Next to review")
        else:
            large.click(decision)
            window.shows(now, "Button", within="To do" if decision == "Send back" else "Done")
            decision = "Accept"
        if left:
            window.hides(f"Task #{ids[now]}", "Groupbox")
    if now == "Asked":
        window.key(window.ESCAPE)
    window.hides(f"Task #{ids[now]}", "Groupbox")
    window.shows("Open large view")
    window.wait(lambda: "(review)" in agent.call("get_task", id=hidden))

    window.click(last)
    window.click("Open large view")
    large = window.inside(f"Task #{ids[last]}")
    large.click("Send back")
    window.shows(last, "Button", within="To do")
    window.shows(f"Task #{ids[last]}", "Groupbox")
    window.key(window.ESCAPE)
    window.click("All")
    window.click("Hidden")
    window.click("Accept")
    window.shows("Hidden", "Button", within="Done")
    window.shows("Hidden.", "Text")


@case
def window_decision_once(env):
    """desktop-app / A decision counts once: a double click neither decides about the next task nor takes it back.

    Steps: click twice at the place of "Accept" in the large view, and then once more after a second; click
    twice at the place of "Accept" in the panel, also for the last task; double-click "Add next task".
    Expected: every double click accepts one task, the later click the next one; the last task stays in Done,
    although "Send back" is now under the pointer; one new task is added, not two.
    """
    agent = env.agent(env.folder("Double"))
    tasks = plan(agent, "One", "Two", "Three", "Four")
    for task in tasks:
        agent.call("finish_task", id=task, summary="There.")
    window = env.window()

    def twice(view, label, then):
        """Clicks a button and at once the one that is in its place afterwards."""
        view.click(label)
        place = view.wait(lambda: view.all(then, "Button")[0])
        window.tool("click_element", elementHandle=place["handle"])

    window.click("One")
    window.click("Open large view")
    twice(window.inside("Task #1"), "Accept", "Accept")
    second = window.inside("Task #2")
    assert second.all("Accept") and not second.usable("Accept") and not second.usable("Send back")
    window.shows("One", "Button", within="Done")
    time.sleep(0.5)
    window.shows("Two", "Button", within="To review")
    second.click("Accept")
    window.shows("Two", "Button", within="Done")
    window.inside("Task #3")
    window.key(window.ESCAPE)
    twice(window, "Accept", "Accept")
    window.shows("Three", "Button", within="Done")
    assert window.all("Accept") and not window.usable("Accept")
    time.sleep(0.5)
    window.shows("Four", "Button", within="To review")
    twice(window, "Accept", "Send back")
    window.shows("Four", "Button", within="Done")
    time.sleep(0.5)
    window.shows("Four", "Button", within="Done")
    window.click("Send back")
    window.shows("Four", "Button", within="To do")
    window.click("Open large view")
    twice(window.inside("Task #4"), "Add next task", "Add next task")
    window.inside("Task #5")
    time.sleep(0.5)
    window.shows("Task #5", "Groupbox")


@case
def window_undo_key(env):
    """desktop-app / Taking back a decision: Ctrl+Z brings a task back to where it was.

    Steps: accept and send back three results in the large view until it closes; press Ctrl+Z three times;
    accept one again and take it back inside the large view; send one back, let an agent start it and press
    Ctrl+Z; accept another, delete a third and press Ctrl+Z twice; type into the search and press Ctrl+Z.
    Expected: the latest decision goes first; every task is back in its place in To review and open, in the
    large view too; what an agent has started stays with a message; the deleted task comes back before
    the accepted one; in a text the key changes only the text.
    """
    agent = env.agent(env.folder("Back"))
    ids = plan(agent, "One", "Two", "Three")
    for task in ids:
        agent.call("finish_task", id=task, summary="There.")
    window = env.window()

    def order(*titles):
        shown = lambda: sorted((e["absolutePosition"]["y"], t) for t in ("One", "Two", "Three") for e in window.all(t, "Button", within="To review"))
        window.wait(lambda: [t for _, t in shown()] == list(titles))

    def opened(title):
        window.wait(lambda: window.all("Title", "TextInput")[0].get("accessibleValue") == title)

    order("One", "Two", "Three")
    window.click("Two")
    window.click("Open large view")
    window.inside("Task #2").click("Accept")
    window.inside("Task #3").click("Send back")
    window.inside("Task #1").click("Accept")
    window.hides("Task #1", "Groupbox")
    order()
    window.wait(lambda: "(done)" in agent.call("get_task", id=1))
    for title, left in (("One", ["One"]), ("Three", ["One", "Three"]), ("Two", ["One", "Two", "Three"])):
        window.shortcut("z")
        order(*left)
        opened(title)
    window.wait(lambda: all("(review)" in agent.call("get_task", id=task) for task in ids))
    window.shortcut("z")
    time.sleep(0.3)
    order("One", "Two", "Three")

    window.click("Open large view")
    window.inside("Task #2").click("Accept")
    window.inside("Task #3")
    window.shortcut("Z")  # As Caps Lock makes it.
    window.inside("Task #2").shows("Accept")
    order("One", "Two", "Three")
    window.key(window.ESCAPE)

    window.click("Send back")
    window.wait(lambda: "(todo)" in agent.call("get_task", id=2))
    agent.call("start_task", id=2)
    window.shows("Two", "Button", within="In progress")
    window.shortcut("z")
    window.shows("Cannot be undone")
    window.shows("Two", "Button", within="In progress")

    window.click("One")
    window.click("Accept")
    window.shows("One", "Button", within="Done")
    window.click("Three")
    window.click("Delete task")
    window.hides("Three", "Button")
    window.shortcut("z")
    order("Three")
    window.shows("One", "Button", within="Done")
    window.type("Search", "e")
    window.shortcut("z")
    time.sleep(0.3)
    window.shows("One", "Button", within="Done")
    window.key(window.ESCAPE)
    window.shortcut("z")
    order("One", "Three")


@case
def window_decision_goes_on(env):
    """desktop-app / Going through To review: a decision in the panel opens the task below.

    Steps: of four tasks in To review, the third with a question, accept the second in the panel; answer
    the question; send the fourth back; accept the first; send it back from Done.
    Expected: the third opens and stays after the answer; below the fourth it goes on with the first, which
    the panel keeps because nothing is left; in Done a decision keeps the task as well.
    """
    agent = env.agent(env.folder("Below"))
    one, two, three, four = plan(agent, "One", "Two", "Three", "Four")
    # In this order, because a result goes to the end of the column.
    agent.call("finish_task", id=one, summary="There.")
    agent.call("finish_task", id=two, summary="There.")
    agent.call("ask_owner", id=three, proposal="P", questions=[{"question": "Sure?", "options": ["Yes", "No"]}])
    agent.call("finish_task", id=four, summary="There.")
    window = env.window()

    def opened(title):
        window.wait(lambda: window.all("Title", "TextInput")[0].get("accessibleValue") == title)

    window.click("Two")
    window.click("Accept")
    window.shows("Two", "Button", within="Done")
    opened("Three")
    window.click("Yes")
    window.shows("Three", "Button", within="To do")
    opened("Three")
    window.click("Four")
    window.click("Send back")
    window.shows("Four", "Button", within="To do")
    opened("One")
    for decision, column in (("Accept", "Done"), ("Send back", "To do")):
        window.click(decision)
        window.shows("One", "Button", within=column)
        time.sleep(0.3)
        opened("One")


@case
def visible_window_undo_key(env):
    """desktop-app / Taking back a decision: Ctrl+Z works with the messages a real keyboard sends.

    Steps: in a real window click into the outcome, accept the task in the panel and press Ctrl+Z as
    Windows reports it; do the same in the large view, then with Caps Lock on.
    Expected: each time the task is back in To review.
    """
    agent = env.agent(env.folder("Keys"))
    for task in plan(agent, "One", "Two"):
        agent.call("finish_task", id=task, summary="There it is.")
    window = env.window(visible=True)
    frame = Frame(window.process)

    def back(view, capital=False):
        view.click("Accept")
        window.shows("One", "Button", within="Done")
        frame.control("Z", capital)
        window.shows("One", "Button", within="To review")
        window.wait(lambda: "(review)" in agent.call("get_task", id=1))

    def outcome():
        # The real pointer can get in the way of a click in a visible window, so it is repeated.
        window.click("One")
        time.sleep(0.3)
        return window.all("There it is.", "Text")[0]

    text = window.wait(outcome)
    window.tool("click_element", elementHandle=text["handle"])
    back(window)
    window.click("Open large view")
    back(window.inside("Task #1"))
    back(window.inside("Task #1"), capital=True)


@case
def window_large_view_add(env):
    """desktop-app / Adding tasks in the large view: one task after the other without leaving it.

    Steps: open an empty new task in the large view; type a title and at once choose "Add next task"; type
    a title and press Ctrl+N at once; do the same in the panel; open the empty one in the large view and
    press Esc until the dialog is closed; look at a task in progress in the large view.
    Expected: each time the dialog stays with a new empty task and the cursor in its title; all titles
    are saved, the empty task is gone; a task in progress offers no next one.
    """
    agent = env.agent(env.folder("Series"))
    plan(agent, "Busy")
    agent.call("start_task", id=1)
    window = env.window()
    window.shortcut("n")
    window.shows("Untitled", "Button", within="To do")
    window.click("Open large view")

    def write(text):
        for character in text:
            window.key(character)

    window.inside("Task #2")
    write("First")
    window.inside("Task #2").click("Add next task")
    window.inside("Task #3")
    window.shows("First", "Button", within="To do")
    write("Second")
    window.shortcut("n")
    window.inside("Task #4")
    window.shows("Second", "Button", within="To do")
    window.key(window.ESCAPE)
    window.key(window.ESCAPE)
    window.hides("Task #4", "Groupbox")
    window.click("Title", "TextInput")
    write("Third")
    window.shortcut("n")
    window.shows("Untitled", "Button", within="To do")
    window.shows("Third", "Button", within="To do")
    window.click("Open large view")
    window.inside("Task #5")
    window.wait(lambda: "First" in agent.call("brief") and "Second" in agent.call("brief"))
    window.key(window.ESCAPE)
    window.key(window.ESCAPE)
    window.hides("Task #5", "Groupbox")
    window.click("Busy")
    window.hides("Untitled", "Button")
    window.click("Open large view")
    busy = window.inside("Task #1")
    busy.shows("Description", "TextInput")
    assert not busy.all("Add next task") and not busy.all("Next to review")


@case
def window_large_view_saves(env):
    """desktop-app / Editing, Large view of a task: leaving the dialog saves the text that is being typed.

    Steps: type into the description in the large view and click an empty part of the card; type more
    and leave with ×, then with a click beside the card; type and press Esc twice.
    Expected: the first click saves and the dialog stays; the others save and close it; Esc gives up only
    the last text, and the second one closes the dialog.
    """
    agent = env.agent(env.folder("Typing"))
    [task] = plan(agent, "Task")
    window = env.window()
    window.click("Task")
    dialog = f"Task #{task}"

    def add(text):
        if not window.all(dialog, "Groupbox"):
            window.click("Open large view")
        large = window.inside(dialog)
        large.type("Description", "")
        window.key(window.END)
        for character in text:
            window.key(character)
        return large

    ways = {
        "a": lambda large: window.tool("click_element", elementHandle=large.root),
        "b": lambda large: large.click("Close"),
        "c": lambda _: window.tool("click_element", elementHandle=window.grip()),
    }
    text = "Do Task"
    for letter, leave in ways.items():
        leave(add(letter))
        text += letter
        window.wait(lambda: f"\n{text}\n" in agent.call("get_task", id=task))
        assert bool(window.all(dialog, "Groupbox")) == (letter == "a")
    add("x")
    window.key(window.ESCAPE)
    window.shows(dialog, "Groupbox")
    window.key(window.ESCAPE)
    window.hides(dialog, "Groupbox")
    assert f"\n{text}\n" in agent.call("get_task", id=task)


@case
def window_task_worktree(env):
    """desktop-app / Worktree of a task: the owner sees in which checkout an agent took a task up.

    Steps: open a task; let an agent start it, name its worktree, finish it and correct the folder to one
    outside of the project and to the main checkout; look at it in the large view; another agent starts
    a task without telling where.
    Expected: the section appears by itself, before there is an outcome, and stays; folders of the
    project are shown relative to it, others in full; nothing is shown while it is unknown.
    """
    main, export, outside = repository(env, "Shop", ".worktrees/export", "../Outside")
    agent = env.agent(main)
    task, silent = plan(agent, "Export", "Silent")
    window = env.window()

    def prose(view=window):
        handles = view.find(matchElementTypeName="Prose")
        return [view.tool("get_element_properties", elementHandle=h).get("accessibleValue") for h in handles]

    window.click("Export")
    window.shows("Description")
    assert not window.all("Worktree")
    agent.call("start_task", id=task)
    window.shows("Export", "Button", within="In progress")
    assert not window.all("Worktree")
    agent.call("update_task", id=task, worktree=str(export))
    window.shows("Worktree")
    window.wait(lambda: prose() == [r".worktrees\export"])
    assert not window.all("Outcome")
    agent.call("finish_task", id=task, summary="Result.", files=["a.rs - code"])
    window.shows("Result.", "Text")
    window.wait(lambda: prose() == [r".worktrees\export", "a.rs - code"])
    tops = [window.all(title)[0]["absolutePosition"]["y"] for title in ("Outcome", "Worktree", "Files")]
    assert tops == sorted(tops)

    window.click("Open large view")
    large = window.inside(f"Task #{task}")
    large.shows("Worktree")
    agent.call("update_task", id=task, worktree=str(outside))
    window.wait(lambda: str(outside) in prose(large))
    agent.call("update_task", id=task, worktree=str(main))
    window.wait(lambda: "Main project folder" in prose(large))
    large.click("Close")

    agent.call("start_task", id=silent)
    window.click("Silent")
    window.hides("Outcome")
    window.hides("Worktree")


OUTCOME = r"""Works.
Second line.

# Shop data
## Changes
- New button **Export**
  - with `Ctrl+E`
1. first
2. *second*

- [x] done
- [ ] open

| Format | Size |
|---|---:|
| **CSV** | 12 KB |
| JSON | 30 KB | extra

> Quoted ~~text~~

---
```rust
let a = "<b>";
```
#28 stays, so does <area>, 2 * 3 * 4 and **this, in D:\Shop\.shive.
[Site](https://example.com/a_b), [file](docs/ui.md), see https://example.com/x."""

# The texts of the outcome as they are read on the screen.
READ = [
    "Works.\nSecond line.", "Shop data", "Changes", "New button Export", "with Ctrl+E", "first", "second",
    "done", "open", "Format", "Size", "CSV", "12 KB", "JSON", "30 KB | extra", "Quoted text", 'let a = "<b>";',
    "#28 stays, so does <area>, 2 * 3 * 4 and **this, in D:\\Shop\\.shive.\n"
    "Site, file (docs/ui.md), see https://example.com/x.",
]


@case
def window_formatted_outcome(env):
    """desktop-app / Formatted texts of agents: Outcome with every element, Not Markdown, Only addresses
    of the web are links.

    Steps: an agent finishes a task with an outcome that has every element, names in angle brackets, a
    number sign, an unfinished mark and a path; asks a question and writes a digest with formats; look at
    the outcome in the panel and in the large view, at the question and at the project.
    Expected: every text is there without its markup and in its order, what is not Markdown stays as it
    was written, the target of a link to a file is shown; the boxes tell what is done.
    """
    agent = env.agent(env.folder("Shop"))
    task, asked = plan(agent, "Export", "Import")
    agent.call("start_task", id=task)
    agent.call("finish_task", id=task, summary=OUTCOME)
    agent.call("ask_owner", id=asked, proposal="P", questions=[{"question": "Is **CSV** `ok`?", "options": ["Yes", "No"]}])
    agent.call("write_digest", area="mobile app", text="## Decisions\n- **CSV** first")
    window = env.window()
    settings = window.project_settings("Shop")
    settings.shows("Decisions", "Text")
    settings.shows("CSV first", "Text")
    settings.click("Close")

    def read(view):
        """Reads from the beginning and then from the end, because only what is on the screen is found."""
        seen, boxes = set(), {}
        for part, wheel in ((READ[0], -3000), (READ[-1], 3000)):
            view.shows(part)
            # Cards have the names of their tasks, and code can be selected like the text of a field.
            found = [(text, e) for text in READ for e in view.all(text) if e["accessibleRole"] in ("Text", "TextInput")]
            tops = [element["absolutePosition"]["y"] for _, element in found]
            assert tops == sorted(tops), found
            seen.update(text for text, _ in found)
            boxes |= {name: e.get("accessibleChecked", False) for name in ("done", "open") for e in view.all(name, "Checkbox")}
            view.tool("scroll_element", elementHandle=found[0][1]["handle"], deltaY=wheel)
        assert seen == set(READ), set(READ) - seen
        assert boxes == {"done": True, "open": False}

    window.click("Export")
    read(window)
    window.click("Open large view")
    large = window.inside(f"Task #{task}")
    read(large)
    large.click("Close")
    window.click("Import")
    window.shows("Is CSV ok?", "Text")


@case
def window_formatted_field(env):
    """desktop-app / Formatted fields: a text is formatted until it is edited, in the panel and in the large view.

    Steps: open a task whose description and note have formats; click a heading and type, save; click
    again, type and give up; click a line that is a link; drag over a line; reach the description with
    Tab; correct the note in the large view and click the description at once; let the agent change the
    description during an edit and give up; correct the overview.
    Expected: every edit shows the source with the cursor in the block that was clicked and ends with a
    formatted text; the upper edge of the field stays; the link and the drag begin no edit; an edit that
    was given up changes nothing, and shows what the agent wrote meanwhile.
    """
    agent = env.agent(env.folder("Fields"))
    link = "https://example.invalid/a/long/address/of/a/page"
    body = f"Why **now**.\n\n## Done when\n- `one` works\n- two\n\n{link}\n\nEnd of it"
    agent.call("add_tasks", tasks=[{"title": "Task", "body": body, "area": "core"}])
    agent.call("add_note", task=1, text="Use *this*:\n- first\n- second")
    agent.call("write_digest", text="# Shop\nSells **things**.")
    window = env.window()

    def source(view, begins, label="Description"):
        """Waits for the change to or from the source of the only field with this name."""
        shown = {"Description": "Done when", "Note": "first", "Overview": "Shop"}[label]
        texts = lambda: [e for e in view.all(shown, "Text")]
        view.wait(lambda: bool(texts()) != begins)

    def top():
        return window.all("Description", "TextInput")[0]["absolutePosition"]["y"]

    def write(text):
        for character in text:
            window.key(character)

    settings = window.project_settings("Fields")
    settings.click("Shop", "Text")
    source(settings, True, "Overview")
    write(" 2")
    settings.click("Close")
    window.click("Task")
    window.wait(lambda: "# Shop 2\nSells **things**." in agent.call("brief"))

    window.shows("Why now.", "Text")
    place = top()
    window.click("Done when", "Text")
    source(window, True)
    assert top() == place
    write(" all")
    window.shortcut(window.RETURN)
    window.shows("Done when all", "Text")
    body = body.replace("Done when", "Done when all")
    window.wait(lambda: f"\n{body}\n" in agent.call("get_task", id=1))
    assert top() == place

    window.click("Done when all", "Text")
    window.hides("Done when all", "Text")
    write("x")
    window.key(window.ESCAPE)
    window.shows("Done when all", "Text")
    window.click(link, "Text")
    last = window.all("End of it", "Text")[0]
    x, y = last["absolutePosition"]["x"], last["absolutePosition"]["y"]
    window.tool("drag_element", elementHandle=last["handle"], target={"x": x + 2, "y": y + 5})
    time.sleep(0.3)
    window.shows("Done when all", "Text")
    assert f"\n{body}\n" in agent.call("get_task", id=1)

    window.click("Title", "TextInput")
    for _ in range(12):
        window.key("\t")
        if not window.all("Done when all", "Text"):
            break
    window.hides("Done when all", "Text")
    window.key(window.END)
    write("?")
    window.key(window.ESCAPE)
    window.shows("Done when all", "Text")

    window.click("Open large view")
    large = window.inside("Task #1")
    large.click("first", "Text")
    source(large, True, "Note")
    write("!")
    large.click("End of it", "Text")
    window.wait(lambda: "owner" not in agent.call("get_task", id=1) and "- first!\n- second" in agent.call("get_task", id=1))
    large.shows("first!", "Text")
    large.hides("Done when all", "Text")
    write("x")
    agent.call("update_task", id=1, body="Changed by **an agent**")
    time.sleep(0.5)
    assert large.all("Description", "TextInput")[0]["accessibleValue"] == body + "x"
    window.key(window.ESCAPE)
    large.shows("Changed by an agent", "Text")
    assert "Changed by **an agent**" in agent.call("get_task", id=1)


@case
def window_formatted_table(env):
    """desktop-app / Formatted texts of agents: Table in the panel.

    Steps: open a task whose outcome has a table of six columns and, as text and as code, a word longer
    than a line; turn the wheel sideways over the table; look at it in the large view.
    Expected: the long words are broken into lines; every column begins at the same place in all rows; in
    the panel the last one is reached by scrolling, while the rest of the panel stays where it is; in the
    large view all columns fit.
    """
    agent = env.agent(env.folder("Shop"))
    [task] = plan(agent, "Settings")
    names = ["Number", "Area", "Environment variable", "Default", "Remarks", "State"]
    rows = [[f"no. {i}", f"area {i}", f"SHIVE_HOME_{i}", f"%USERPROFILE%/{i}", "changes the folder " * i, f"done {i}"]
            for i in range(1, 4)]
    lines = [names, ["---"] * 6, *rows]
    agent.call("start_task", id=task)
    agent.call("finish_task", id=task, summary="\n".join([
        "Table:", "", *[f"| {' | '.join(line)} |" for line in lines], "", "w" * 60, "```", "c" * 90, "```",
    ]))
    window = env.window()
    window.click("Settings")
    window.shows("Table:", "Text")

    def columns(view):
        """The names of the columns that are on the screen, each at the same place in all rows."""
        edge = window.span(view.all("Copy outcome", "Button")[0])[1]
        shown = []
        for k, name in enumerate(names):
            spans = [{window.span(e) for e in view.all(row[k].strip(), "Text")} for row in [names, *rows]]
            if common := set.intersection(*spans):
                [(_, right)] = common
                shown.append((name, right <= edge))
            else:
                assert not any(spans[1:]), (name, spans)
        return shown

    def fixed():
        return [window.span(window.all(name)[0]) for name in ("Table:", "Copy outcome", "Priority")]

    before = fixed()
    assert columns(window)[0] == ("Number", True)
    assert ("State", True) not in columns(window), "wider than the panel"
    for word in ("w" * 60, "c" * 90):
        [element] = window.all(word)
        assert window.span(element)[1] <= before[1][1] and element["size"]["height"] > 25, element
    window.tool("scroll_element", elementHandle=window.all("area 1", "Text")[0]["handle"], deltaX=-1000)
    window.wait(lambda: columns(window)[-1] == ("State", True))
    assert fixed() == before

    window.click("Open large view")
    large = window.inside(f"Task #{task}")
    large.shows("Table:", "Text")
    assert columns(large) == [(name, True) for name in names]


@case
def window_outcome_copied(env):
    """desktop-app / Formatted texts of agents: Selection while agents work, and copying an outcome.

    Steps: select a word of the outcome with a double-click, let an agent change another task, copy the
    word and paste it into the search; press on the outcome and then Esc; open the task again, type into
    the description and press on the outcome; copy the whole outcome with its button and paste it into the
    description.
    Expected: the word is still selected after the change; Esc closes the task; the press on the outcome
    saves the description; what is pasted in the end is the text of the agent with all its markup.
    """
    agent = env.agent(env.folder("Shop"))
    task, other = plan(agent, "Export", "Other")
    agent.call("start_task", id=task)
    first = " ".join(["data"] * 12)
    outcome = first + "\n\n## Changes\n- **New** button\n\n| A | B |\n|---|---|\n| `1` | 2 |"
    agent.call("finish_task", id=task, summary=outcome)
    window = env.window()
    window.click("Export")
    window.click(first, "Text", action="DoubleClick")
    agent.call("start_task", id=other)
    window.shows("Other", "Button", within="In progress")
    window.shortcut("c")
    window.click("Search", "TextInput")
    window.shortcut("v")
    window.wait(lambda: window.all("Search", "TextInput")[0].get("accessibleValue") == "data")
    window.key(window.ESCAPE)
    window.click(first, "Text")
    window.key(window.ESCAPE)
    window.hides("Outcome")

    window.click("Export")
    window.type("Description", "")
    window.key(window.END)
    window.key("!")
    window.click(first, "Text")
    window.wait(lambda: "\nDo Export!\n" in agent.call("get_task", id=task))

    window.click("Copy outcome")
    window.shows("Outcome copied")
    window.click("Description", "TextInput")
    window.shortcut("a")
    window.shortcut("v")
    window.key(window.CONTROL, "Press")
    window.key(window.RETURN)
    window.key(window.CONTROL, "Release")
    window.wait(lambda: agent.call("get_task", id=task).count(outcome) == 2)


@case
def window_message_waits(env):
    """desktop-app / Messages in front of dialogs: a message does not vanish while the owner points at it.

    Steps: delete a note in the large view, point at "Undo" for eleven seconds, click it.
    Expected: the message is still there and brings the note back; the dialog stays open.
    """
    agent = env.agent(env.folder("Wait"))
    [task] = plan(agent, "Task")
    agent.call("add_note", task=task, text="One")
    window = env.window()
    window.click("Task")
    window.click("Open large view")
    large = window.inside(f"Task #{task}")
    large.click("Delete note")
    window.hover("Undo")
    time.sleep(11)
    window.click("Undo")
    large.shows("Note", "TextInput")
    window.wait(lambda: notes_of(agent, task) == ["agent: One"])


@case
def window_plain_review(env):
    """desktop-app / Waiting for an answer: only a question gets the red triangle, not a finished task.

    Steps: an agent finishes one task and asks about another.
    Expected: both are in "To review"; the triangle is only on the card with the question.
    """
    agent = env.agent(env.folder("Review"))
    done, asked = plan(agent, "Built", "Open")
    agent.call("finish_task", id=done, summary="It works.")
    agent.call("ask_owner", id=asked, proposal="P", questions=[{"question": "Sure?", "options": ["Yes", "No"]}])
    window = env.window()
    window.shows("Built", "Button", within="To review")
    window.shows("Open", "Button", within="To review")
    [mark] = window.wait(lambda: window.all("Waiting for your answer", within="To review"))
    place = mark["absolutePosition"]["y"] - window.top("Open")
    assert 0 < place < 80, f"the triangle is on the other card: {place}"


@case
def window_unanswered(env):
    """board / Questions: moving a waiting task is no answer.

    Steps: an agent asks; move the card to "To do" with its menu; answer there.
    Expected: the triangle stays and starting is refused until the answer.
    """
    agent = env.agent(env.folder("Moved"))
    [task] = plan(agent, "Sync")
    agent.call("ask_owner", id=task, proposal="P", questions=[{"question": "Sure?", "options": ["Yes", "No"]}])
    window = env.window()
    window.click("Sync", button="Right")
    window.click("To do", "Button")
    window.shows("Waiting for your answer", within="To do")
    window.wait(lambda: "(todo)" in agent.call("get_task", id=task))
    assert "waiting for the owner" in agent.refused("start_task", id=task)
    window.click("Sync")
    window.click("Yes")
    window.hides("Waiting for your answer")
    window.wait(lambda: "owner: Yes" in agent.call("get_task", id=task))
    window.wait(lambda: "Sync" in agent.call("brief"))
    assert "owner: Yes" in agent.call("start_task", id=task)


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
        # Behind the search come three window buttons, the names of two columns, "New task" and "Other".
        window.click("Search", "TextInput")
        for key in [window.TAB] * 8 + [window.MENU]:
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


OPTION = "Tasks in the project folder"


@case
def window_folder_option(env):
    """desktop-app / Option for the project folder: on, off and Undo, without touching other files.

    Steps: turn the option on in the settings of the project; write a task; put a file of somebody else
    into `.shive`; turn the option off, choose "Undo", turn it off again with nothing else in the folder.
    Expected: off by default and nothing made; on writes the tasks at once and later changes too; off
    leaves only the other file; "Undo" brings the same bytes back; at the end the folder is gone.
    """
    folder = env.folder("Shop")
    plan(env.agent(folder), "Before")
    window = env.window()
    window.shows("Before", "Button")

    def switch():
        settings = window.project_settings("Shop")
        settings.click(OPTION, "Checkbox")
        settings.click("Close")

    skill = folder / ".claude" / "skills" / "shive" / "SKILL.md"
    settings = window.project_settings("Shop")
    assert not settings.all(OPTION, "Checkbox")[0].get("accessibleChecked") and not (folder / ".shive").exists()
    settings.click("Close")
    switch()
    window.wait(lambda: (folder / ".shive" / "tasks" / "1.md").exists())
    window.write_task("Typed here")
    window.wait(lambda: b"Typed here" in files(folder).get("tasks/2.md", b""))
    window.key(window.ESCAPE)
    window.wait(skill.exists)
    (folder / ".shive" / "mine.txt").write_text("mine")
    before = files(folder)
    switch()
    window.wait(lambda: list(files(folder)) == ["mine.txt"])
    assert not (folder / ".claude").exists()
    window.shows("Typed here", "Button")
    window.click("Undo")
    window.wait(lambda: files(folder) == before)
    (folder / ".shive" / "mine.txt").unlink()
    switch()
    window.wait(lambda: not (folder / ".shive").exists())
    window.shows("Before", "Button")


@case
def window_folder_changes(env):
    """desktop-app / Option for the project folder: the window follows the files and says when they are gone.

    Steps: open a folder that brings a task along; change its file; take the folder away and bring it back.
    Expected: the option is on by itself, the change shows without a click, a message says that the folder
    is gone, the board keeps the task, and what was written meanwhile is in the folder afterwards.
    """
    folder = env.folder("Shop")
    share(folder, "Corner shop")
    tasks = folder / ".shive" / "tasks"
    tasks.mkdir()
    (tasks / "7.md").write_text("---\nstatus: todo\narea: ui\n---\n# Carried\n", encoding="utf-8")
    plan(env.agent(env.folder("Other")), "Elsewhere")
    window = env.window(SHIVE_CHOOSES=str(folder))
    window.click("Project: Other")
    window.click("Open project…")
    window.shows("Project: Corner shop")
    window.shows("Carried", "Button")
    settings = window.project_settings("Corner shop")
    settings.click(OPTION, "Checkbox")
    settings.click("Close")
    window.wait(lambda: not (folder / ".shive").exists())
    window.click("Undo")
    window.wait(lambda: (tasks / "7.md").exists())
    text = (tasks / "7.md").read_text(encoding="utf-8")
    (tasks / "7.md").write_text(text.replace("Carried", "Changed outside"), encoding="utf-8")
    window.shows("Changed outside", "Button")
    (folder / ".shive").rename(folder / "away")
    window.shows("The folder .shive is gone")
    window.write_task("Meanwhile")
    window.shows("Changed outside", "Button")
    assert not (folder / ".shive").exists()
    (folder / "away").rename(folder / ".shive")
    window.wait(lambda: any(b"Meanwhile" in text for text in files(folder).values()))


@case
def window_folder_delete(env):
    """desktop-app / Option for the project folder: a deleted project comes back from its folder.

    Steps: share a project, delete it in the settings, open its folder again.
    Expected: the question says that the folder keeps the tasks; they return with their numbers.
    """
    folder = env.folder("Shop")
    share(folder, "Shop")
    [task] = plan(env.agent(folder), "Kept in the folder")
    window = env.window(SHIVE_CHOOSES=str(folder))
    window.click("Project: Shop")
    window.click("Settings")
    window.click("Danger")
    window.click("Delete…")
    window.shows("Delete this project?", "Groupbox")
    window.shows("Confirm", "Button")
    window.click("Confirm")
    window.shows("Project removed")
    assert (folder / ".shive" / "tasks" / f"{task}.md").exists()
    window.click("Open project…")
    window.shows("Kept in the folder", "Button")
    assert f"#{task} " in env.agent(folder).call("brief")


@case
def window_folder_create(env):
    """desktop-app / Option for the project folder: a new project can begin with it.

    Steps: create a project with the option; write a task.
    Expected: `.shive` is there at once, and then has the task.
    """
    plan(env.agent(env.folder("Before")), "Old")
    window = env.window()
    window.click("Project: Before")
    window.click("Create project…")
    dialog = window.inside("Create project")
    dialog.type("Name", "Travel")
    dialog.click(OPTION, "Checkbox")
    dialog.click("Create")
    window.shows("Project: Travel")
    window.wait(lambda: "project.md" in files(env.path / "Travel"))
    window.write_task("Pack")
    window.wait(lambda: any(b"Pack" in text for text in files(env.path / "Travel").values()))


@case
def window_folder_refused(env):
    """desktop-app / Option for the project folder: what cannot be written is said, and the option is off.

    Steps: `.shive` is a file, so no folder can be made; turn the option on; remove the file; try again.
    Expected: a message with the reason, the option off, the file untouched; then it works.
    """
    folder = env.folder("Shop")
    plan(env.agent(folder), "Task")
    (folder / ".shive").write_text("mine")
    window = env.window()
    settings = window.project_settings("Shop")
    settings.click(OPTION, "Checkbox")
    window.shows("Tasks not written to the folder")
    window.wait(lambda: not settings.all(OPTION, "Checkbox")[0].get("accessibleChecked"))
    assert (folder / ".shive").read_text() == "mine"
    (folder / ".shive").unlink()
    settings.click(OPTION, "Checkbox")
    window.wait(lambda: (folder / ".shive" / "tasks" / "1.md").exists())


@case
def window_folder_conflict(env):
    """desktop-app / Message about files that cannot be understood: it names the file once.

    Steps: open a shared project; put a Git conflict into the file of its task; repair it.
    Expected: one message with the name of the file, the card stays, and the repaired title appears.
    """
    folder = env.folder("Shop")
    share(folder, "Shop")
    [task] = plan(env.agent(folder), "Steady")
    window = env.window()
    window.shows("Steady", "Button")
    file = folder / ".shive" / "tasks" / f"{task}.md"
    good = file.read_text(encoding="utf-8")
    file.write_text(good.replace("# Steady", "<<<<<<< a\n# One\n=======\n# Two\n>>>>>>> b"), encoding="utf-8")
    window.shows("Conflict in a file of the folder")
    time.sleep(2.5)
    window.hides("Conflict in a file of the folder ×2")
    window.shows("Steady", "Button")
    file.write_text(good.replace("Steady", "Two"), encoding="utf-8")
    window.shows("Two", "Button")


@case
def window_folder_marks(env):
    """desktop-app / Changes from the project folder: marks and one message, also after a restart.

    Steps: share a project and open it; change it over MCP; change two files and add one by hand; open one
    of the tasks; close the window; change a file and let an agent read it first; start again; once more.
    Expected: no mark for the first loading and for MCP; three marks and one message with the numbers;
    opening removes one for good; the second start tells about the new change, the third is silent.
    """
    MARK, NEWS = "Changed outside of Shive", "Changes from the project folder"
    folder = env.folder("Shop")
    share(folder, "Shop")
    (folder / ".shive" / "tasks").mkdir()
    (folder / ".shive" / "tasks" / "1.md").write_text("# Alpha\n", encoding="utf-8")
    agent = env.agent(folder)
    beta, gamma = plan(agent, "Beta", "Gamma")
    window = env.window()
    window.shows("Gamma", "Button")
    agent.call("update_task", id=beta, title="Beta 2")
    window.shows("Beta 2", "Button")
    assert not window.all(MARK) and not window.all(NEWS)

    def leave():
        try:
            window.click("Close window")
        except OSError:
            pass  # The process may end before it answers.
        assert window.process.wait(timeout=5) == 0

    told = lambda text: [t for t in window.all(NEWS) if t.get("accessibleDescription") == text]
    away = folder / "away"
    (folder / ".shive").rename(away)
    file = away / "tasks" / f"{beta}.md"
    file.write_text(file.read_text(encoding="utf-8").replace("todo", "review") + "\n## Outcome\n\nReady.\n", encoding="utf-8")
    file = away / "tasks" / f"{gamma}.md"
    file.write_text(file.read_text(encoding="utf-8").replace("Do Gamma", "Do more"), encoding="utf-8")
    (away / "tasks" / "delta.md").write_text("# Delta\n", encoding="utf-8")
    away.rename(folder / ".shive")
    window.wait(lambda: told("To review: 1 \u00b7 New: 1 \u00b7 Changed: 1"))
    assert len(window.all(MARK)) == 3
    window.click("Gamma")
    window.wait(lambda: len(window.all(MARK)) == 2)
    window.key(window.ESCAPE)
    leave()

    by_hand(folder, "tasks/1.md", lambda t: t + "\nMore words.\n")
    agent.call("brief")
    window = env.window()
    window.wait(lambda: told("Changed: 1"))
    assert len(window.all(MARK)) == 3
    leave()
    window = env.window()
    window.wait(lambda: len(window.all(MARK)) == 3)
    time.sleep(1.5)
    assert not window.all(NEWS)


@case
def visible_window_folder_dialog(env):
    """desktop-app / One folder dialog: the real dialog of Windows opens once.

    Steps: open Create project; click Change four times; cancel the dialog; click once more; cancel.
    Expected: one dialog, and the window behind it is blocked; after the cancel the window takes input
    again, and the next click opens the next dialog.
    """
    plan(env.agent(env.folder("Shop")), "One")
    window = env.window(visible=True)
    main = Frame(window.process).window
    enabled = lambda: ctypes.windll.user32.IsWindowEnabled(main)
    window.click("Project: Shop")
    window.click("Create project…")
    for clicks in (4, 1):
        for _ in range(clicks):
            window.click("Change…")
        window.wait(lambda: folder_dialogs(window.process))
        time.sleep(1.5)
        dialogs = folder_dialogs(window.process)
        blocked = not enabled()
        for dialog in dialogs:
            ctypes.windll.user32.PostMessageW(dialog, 0x0111, 2, 0)  # WM_COMMAND, IDCANCEL
        window.wait(lambda: not folder_dialogs(window.process))
        assert len(dialogs) == 1 and blocked, (len(dialogs), blocked)
        window.wait(enabled)


@case
def window_code_weight(env):
    """desktop-app / Weight of code within a line: a name is as heavy as in a heading.

    Steps: finish a task with the same name as code in a heading and in a sentence of its own, as plain
    text, and touched by letters, bold and italic text; compare how much the letters cover.
    Expected: the name covers as much in the sentence as in the heading, and more than plain code does;
    the last lines have the width of their letters, so no sign of the markup is among them.
    """
    agent = env.agent(env.folder("Shop"))
    [task] = plan(agent, "One")
    agent.call("start_task", id=task)
    lines = ["### `markdown.rs`", "`markdown.rs`", "`markdown.rs`y", "w`markdown.rs`", "`markdown.rs`**y**", "*w*`markdown.rs`", "**w `markdown.rs`**"]
    agent.call("finish_task", id=task, summary="\n\n".join(lines))
    window = env.window()
    window.click("One")
    window.shows("w markdown.rs", "Text")
    heading, sentence = window.all("markdown.rs", "Text")
    picture = window.pixels()
    ink = [window.ink(element, 100, picture) for element in (heading, sentence)]
    assert ink[0][0] == ink[1][0], ink
    for label in ("markdown.rsy", "wmarkdown.rs", "w markdown.rs"):
        for element in window.all(label, "Text"):
            right = window.ink(element, 200, picture)[1]
            assert 0 < right - ink[1][1] < 18, (label, right, ink)
    return f"ink {ink}"


@case
def window_newer_version(env):
    """desktop-app / Newer version: a window tells that a newer Shive was installed and starts it on demand.

    Steps: run an installed copy; install the same version again, then a newer one, the way `install.ps1`
    does; close the message; type words for an agent, and a note without leaving the field; press the sign in
    the top bar.
    Expected: the same version is no news; the newer one is told once, and after closing the message the sign
    stays; the old window ends and the new one shows the same project, has both texts and no sign.
    """
    agent = env.agent(env.folder("Update"))
    plan(agent, "Task")
    program = env.path / "app" / "shive.exe"
    program.parent.mkdir()

    def install(newer):
        if program.exists():
            program.rename(program.with_name(f"shive.exe.{newer}.old"))
        shutil.copy2(GUI, program)
        written = GUI.stat().st_mtime + newer
        os.utime(program, (written, written))

    install(0)
    window = env.window(program=program)
    sign, message = "Restart Shive for the newer version", "There is a newer version"
    install(0)
    time.sleep(2.5)
    assert not window.all(sign) and not window.all(message)
    install(60)
    window.shows(message)
    window.shows("Restart Shive")
    window.click("Close")
    window.hides(message)
    window.shows(sign)

    window.click("Project: Update")
    window.click("Delegate tasks…")
    dialog = window.inside("Delegate tasks")
    dialog.type("What matters this time", "Be quick")
    dialog.click("Close")
    window.click("Task")
    window.type("New note", "Half a thought")
    window.click(sign)
    window.process.wait(10)
    window.attach()
    try:
        window.shows("Project: Update")
        assert not window.all(sign) and not window.all(message)
        assert "Half a thought" in agent.call("get_task", id=1)
        window.click("Project: Update")
        window.click("Delegate tasks…")
        field = window.inside("Delegate tasks").all("What matters this time", "TextInput")[0]
        assert field["accessibleValue"] == "Be quick", field
    finally:
        # The new window is not a child of this scenario, and its file can be removed only once it has ended.
        for dialog in window.all("Delegate tasks", "Groupbox"):
            window.key(window.ESCAPE)
        window.click("Close window")
        window.wait(lambda: program.unlink() or True)
