"""Scenarios played by agents over MCP."""

import concurrent.futures
import re
import shutil
import sqlite3
import subprocess
import threading
import time

from harness import case, memory_mb


def plan(agent, *titles, area="core"):
    """Adds tasks and returns their numbers."""
    reply = agent.call("add_tasks", tasks=[{"title": t, "body": f"Do {t}", "area": area} for t in titles])
    return [int(word.strip(",.")[1:]) for word in reply.split() if word.startswith("#")]


@case
def mcp_handoff(env):
    """agent-mcp / Handoff: agent B learns what agent A did from brief alone.

    Steps: A plans two tasks, starts and finishes the first; B, a new process, calls brief.
    Expected: B sees the outcome of the first task, the second task as next, and not the bodies.
    """
    folder = env.folder("Demo")
    a = env.agent(folder)
    assert "no board yet" in a.call("brief")
    first, second = plan(a, "Build parser", "Build printer")
    assert "Do Build parser" in a.call("start_task", id=first)
    a.call("finish_task", id=first, summary="Parser reads TOML.\nNo recursion.", files=["src/parse.rs - entry point"])

    b = env.agent(folder)
    brief = b.call("brief")
    assert f"#{first} [core] Build parser: Parser reads TOML." in brief, brief
    assert brief.index("=== Next ===") < brief.index(f"#{second} [core] Build printer")
    assert "Do Build" not in brief and "No recursion" not in brief
    full = b.call("get_task", id=first)
    assert "No recursion." in full and "src/parse.rs - entry point" in full


@case
def mcp_claim_race(env):
    """agent-mcp / Claiming: exactly one of several agents gets a task.

    Steps: four processes call start_task for the same task at the same moment.
    Expected: one succeeds, three are told that the task is already in progress.
    """
    agents = [env.agent(env.folder("Race"))]
    agents += [env.agent(env.path / "Race") for _ in range(3)]
    [task] = plan(agents[0], "Only once")
    barrier, wins, losses = threading.Barrier(4), [], []

    def claim(agent):
        agent.call("brief")
        barrier.wait()
        try:
            wins.append(agent.call("start_task", id=task))
        except Exception as error:
            losses.append(str(error))

    threads = [threading.Thread(target=claim, args=[agent]) for agent in agents]
    [t.start() for t in threads]
    [t.join() for t in threads]
    assert len(wins) == 1 and all("already in progress" in text for text in losses), (wins, losses)


@case
def mcp_rules(env):
    """agent-mcp / Rules: invalid moves are refused with an explanation and change nothing.

    Steps: finish without a summary, start a finished task, reorder a task in review, release a
    queued task, add a batch with one empty title, read a missing task.
    Expected: each call is an error that says why; the board stays as it was.
    """
    agent = env.agent(env.folder("Rules"))
    first, second = plan(agent, "One", "Two")
    assert "summary" in agent.refused("finish_task", id=first, summary=" ")
    agent.call("finish_task", id=first, summary="Done")
    assert "Only the owner" in agent.refused("start_task", id=first)
    assert "queue" in agent.refused("update_task", id=first, before=second)
    assert "not in progress" in agent.refused("update_task", id=second, release=True)
    before = agent.call("brief")
    batch = [{"title": "Fine", "body": "", "area": "x"}, {"title": " ", "body": "", "area": "x"}]
    assert "title" in agent.refused("add_tasks", tasks=batch)
    assert agent.call("brief") == before
    assert "no task #999" in agent.refused("get_task", id=999)


@case
def mcp_reorder_release(env):
    """agent-mcp / Correcting the route: reorder, release and edit a task.

    Steps: move the third task before the first, start it, release it, change its title and area.
    Expected: brief lists it first with the new title and area.
    """
    agent = env.agent(env.folder("Order"))
    first, _, third = plan(agent, "A", "B", "C")
    agent.call("update_task", id=third, before=first)
    agent.call("start_task", id=third)
    agent.call("update_task", id=third, release=True, before=first, title="C2", area="UI")
    queue = agent.call("brief").split("=== Next ===\n")[1]
    assert queue.startswith(f"#{third} [ui] C2\n#{first} [core] A"), queue


@case
def mcp_digest(env):
    """agent-mcp / Digests: covered outcomes leave brief, later ones stay, wrong covers fail.

    Steps: finish nine tasks, digest eight of them, read the project and the area brief.
    Expected: brief first asks for a digest; afterwards it shows only the ninth outcome and the
    first line of the digest, while the area brief shows the whole digest.
    """
    agent = env.agent(env.folder("Digest"))
    tasks = plan(agent, *[f"T{i}" for i in range(9)])
    for task in tasks:
        agent.call("finish_task", id=task, summary=f"Outcome {task}.")
    assert "await a digest" in agent.call("brief")
    assert "not a finished task" in agent.refused("write_digest", area="ui", text="x", covers=tasks[:1])
    agent.call("write_digest", area="core", text="Core is complete.\nPitfall: order matters.", covers=tasks[:8])
    agent.call("write_digest", text="A demo project.")
    brief = agent.call("brief")
    assert "core (0 open, 9 finished): Core is complete." in brief and "A demo project." in brief, brief
    assert f"Outcome {tasks[8]}." in brief and f"Outcome {tasks[0]}." not in brief and "Pitfall" not in brief
    assert "Pitfall: order matters." in agent.call("brief", area="Core")


@case
def mcp_direction(env):
    """agent-mcp / Tasks are a direction: every way to a task tells the agent how to take it.

    Steps: read the instructions; start a task without calling brief.
    Expected: the instructions fit into what clients keep and cover gaps, neighbouring work, open
    questions and context; start_task repeats that the task is a direction and names ask_owner.
    """
    agent = env.agent(env.folder("Way"))
    rules = agent.send("server/discover")["result"]["instructions"]
    assert len(rules) < 2000, len(rules)
    for part in ("direction, not a specification", "Fill such gaps", "task of its own", "ask_owner", "without `brief`", "Overview", "`routine`"):
        assert part in rules, part
    [task] = plan(agent, "Export")
    text = agent.call("start_task", id=task)
    assert "A direction, not a specification" in text and "ask_owner" in text, text
    assert "direction" not in agent.call("get_task", id=task)
    return f"instructions {len(rules)} chars"


@case
def mcp_once(env):
    """agent-mcp / Told once: the context comes with the first task and is not repeated, brief is always complete.

    Steps: write a long and a short digest and two standing notes; a new agent starts three tasks without
    brief, two of them in one area; a note and a digest change before a fourth; another agent calls brief with
    the area and starts a task; brief is called again. Then tasks are added to a known and to a new area.
    Expected: the first task brings the notes, the start of the digest and how to take it; the next one only
    itself; another area brings its digest only; what has changed is told again, the rest is not; nothing of
    what brief showed comes back with a task, and a second brief equals the first; only a new area is pointed
    out, with the known ones.
    """
    folder = env.folder("Once")
    author = env.agent(folder)
    ids = plan(author, "A1", "A2", "A3", "A4") + plan(author, "B1", area="ui")
    for note in ("Rule one", "Rule two"):
        author.call("add_note", text=note)
    window_notes = sqlite3.connect(env.home / "shive.db")
    window_notes.execute("UPDATE note SET author = 'owner'")
    window_notes.commit()
    author.call("write_digest", area="core", text="Core works.\n" + "- a pitfall of the core\n" * 60 + "- the last line")
    author.call("write_digest", area="ui", text="Dialogs use one frame.")

    agent = env.agent(folder)
    first = agent.call("start_task", id=ids[0], worktree=str(folder))
    for part in ("Do A1", "Rule one", "Rule two", "=== Area core ===\nCore works.", "shows the rest", "A direction"):
        assert part in first, (part, first)
    assert "the last line" not in first and len(first) < 1600, first
    second = agent.call("start_task", id=ids[1], worktree=str(folder))
    assert second.splitlines()[2:] == ["Do A2"], second
    other = agent.call("start_task", id=ids[4], worktree=str(folder))
    assert "Dialogs use one frame." in other and "Rule" not in other and "rest" not in other, other
    window_notes.execute("UPDATE note SET body = 'Rule three' WHERE body = 'Rule two'")
    window_notes.commit()
    author.call("write_digest", area="core", text="Core is new.")
    third = agent.call("start_task", id=ids[2], worktree=str(folder))
    assert "Rule three" in third and "Core is new." in third and "Rule one" not in third, third

    late = env.agent(folder)
    brief = late.call("brief", area="core")
    assert "Rule one" in brief and "Core is new." in brief
    last = late.call("start_task", id=ids[3], worktree=str(folder))
    assert "Rule" not in last and "Core is new." not in last, last
    window_notes.close()
    assert late.call("brief") == late.call("brief") and "Rule one" in late.call("brief")

    add = lambda area: author.call("add_tasks", tasks=[{"title": "T", "body": "", "area": area}])
    assert add("UI").endswith("to Once."), "the area is known"
    answer = add("interface")
    assert "New area: interface." in answer and "core" in answer and "ui" in answer, answer


@case
def mcp_cost(env):
    """agent-mcp / Budgets: what the usual ways of working cost an agent, in characters and calls.

    Steps: on a board with an overview of 1 300 characters, 800 of owner notes and a digest of 4 000, new agents
    add a task, read one, do one, and do three of one area, each as the instructions say.
    Expected: every way stays below its limit; adding and reading need one call.
    """
    folder = env.folder("Cost")
    author = env.agent(folder)
    author.call("write_digest", text="The app keeps orders. " * 60)
    plan(author, *[f"Task {i} with a usual title" for i in range(6)])
    for i in range(4):
        author.call("add_note", text=f"Rule {i}: " + "do it like this. " * 12)
    board = sqlite3.connect(env.home / "shive.db")
    board.execute("UPDATE note SET author = 'owner'")
    board.commit()
    board.close()
    author.call("write_digest", area="core", text="The core works.\n" + "- one of its pitfalls is explained here\n" * 100)

    hello = author.send("server/discover")["result"]["instructions"]
    fixed = len(hello) + len(str(author.send("tools/list")["result"]["tools"]))

    def cost(*calls):
        agent = env.agent(folder)
        return sum(len(str(arguments)) + len(agent.call(tool, **arguments)) for tool, arguments in calls)

    def work(task):
        start = ("start_task", {"id": task, "worktree": str(folder)})
        return start, ("finish_task", {"id": task, "summary": "It works now.", "routine": True})

    brief = ("brief", {})
    add = ("add_tasks", {"tasks": [{"title": "New", "body": "Why and what.", "area": "core"}]})
    read = ("get_task", {"id": 1})
    ways = {
        "add": ((add,), 200), "add after brief": ((brief, add), 4000),
        "read": ((read,), 200), "read after brief": ((brief, read), 4000),
        "one": ((brief, *work(1)), 5000), "three": ((brief, *work(2), *work(3), *work(4)), 5600),
    }
    costs = {name: (cost(*calls), len(calls), limit) for name, (calls, limit) in ways.items()}
    report = f"always {fixed}; " + "; ".join(f"{name} {chars} in {calls}" for name, (chars, calls, _) in costs.items())
    assert len(hello) < 1900 and all(chars < limit for chars, _, limit in costs.values()), report
    return report


@case
def mcp_formatted(env):
    """agent-mcp / Formatted texts: agents may format, lists show plain words, full texts stay as written.

    Steps: read the instructions; finish tasks with outcomes that begin with a heading, bold text, a rule,
    a block of code, a table, a path and with nothing but a rule; write a digest that begins with a
    heading; describe a task with the headings that answers used to have.
    Expected: the instructions name Markdown and the plain first sentence; brief and search show only the
    words of the first line that has some; get_task and the area brief return every text unchanged; the
    parts that Shive adds look different from headings in a text.
    """
    agent = env.agent(env.folder("Format"))
    rules = agent.send("server/discover")["result"]["instructions"]
    assert "Markdown" in rules and "plain sentence" in rules and len(rules) < 2000, len(rules)

    outcomes = {
        "## Export writes `CSV`\n\n- one": "Export writes CSV",
        "**Import** reads [the file](https://example.com/a), not ~~XML~~.\nMore.": "Import reads the file, not XML.",
        "---\n\nFilters stay.": "Filters stay.",
        "```\nlet a = 2 * 3 * 4;\nlet b;\n```": "let a = 2 * 3 * 4;",
        "| Format | Size |\n|---|---|\n| CSV | 1 |": "Format  Size",
        "- [x] Kept in D:\\Shop\\.shive with **kwargs, <area> and snake_case": r"Kept in D:\Shop\.shive with **kwargs, <area> and snake_case",
        "***": "***",
    }
    for task, (outcome, first) in zip(plan(agent, *[f"T{i}" for i in range(len(outcomes))]), outcomes.items()):
        agent.call("finish_task", id=task, summary=outcome)
        title = f"#{task} [core] T{task - 1}"
        assert f"{title}: {first}\n" in agent.call("brief"), agent.call("brief")
        assert f"{title}: {first} (review)" in agent.call("search", query=f"T{task - 1}")
        assert agent.call("get_task", id=task).endswith(f"\n=== Outcome ===\n{outcome}\n")

    digest = "# Core\nWorks.\n\n## Pitfalls\n- none"
    agent.call("write_digest", area="core", text=digest)
    assert "finished): Core\n" in agent.call("brief") and digest in agent.call("brief", area="core")

    body = "Why\n\n## Notes\n- owner: not a note\n\n## Outcome\nNot one either."
    agent.call("add_tasks", tasks=[{"title": "Parts", "body": body, "area": "core"}])
    text = agent.call("start_task", id=len(outcomes) + 1)
    assert body in text and "=== How to take it ===" in text and "=== Outcome" not in text, text


@case
def mcp_context(env):
    """agent-mcp / Context where it is needed: a routine fix stays out of brief, the overview stays short.

    Steps: finish a feature, a fix as routine, and a task the owner wants remembered as routine;
    write an overview that is too long.
    Expected: brief lists the feature and the remembered task only, the fix is still found; the
    long overview is refused and the old one stays.
    """
    agent = env.agent(env.folder("Context"))
    feature, fix = plan(agent, "Export", "Typo")
    agent.call("add_tasks", tasks=[{"title": "Format", "body": "", "area": "core", "remember": True}])
    kept = fix + 1
    assert "wants this remembered" in agent.call("start_task", id=kept)
    agent.call("finish_task", id=feature, summary="Export writes CSV.")
    assert "remember" not in agent.call("finish_task", id=fix, summary="Typo is gone.", routine=True)
    assert f"covers [{kept}]" in agent.call("finish_task", id=kept, summary="Dates are ISO.", routine=True)
    brief = agent.call("brief")
    assert "Export writes CSV." in brief and "Dates are ISO." in brief and "Typo is gone." not in brief, brief
    assert "(0 open, 3 finished)" in brief
    assert "Typo is gone." in agent.call("get_task", id=fix) and f"#{fix}" in agent.call("search", query="typo")

    agent.call("write_digest", text="ó" * 2000)
    assert "digests of areas" in agent.refused("write_digest", text="x" * 2001)
    assert "ó" * 2000 in agent.call("brief")


@case
def mcp_priority(env):
    """board / Priority, agent-mcp / Most urgent first: the priority says when, the place on the board stays.

    Steps: add a task of every priority in reverse order; make the last normal one urgent; put the
    one for whenever before the urgent one; make all of them normal; send a made-up priority.
    Expected: brief lists urgent before normal before whenever, equal ones as on the board; being put
    first changes no priority; without priorities the order is the one of the board.
    """
    agent = env.agent(env.folder("Prio"))
    levels = [("W", "whenever"), ("A", "normal"), ("B", "normal"), ("U", "urgent")]
    agent.call("add_tasks", tasks=[{"title": t, "body": "", "area": "x", "priority": p} for t, p in levels])
    later, a, b, urgent = range(1, 5)

    def queue():
        lines = agent.call("brief").split("=== Next ===\n")[1].split("\n\n")[0].splitlines()
        return [line.replace(" [x] ", " ") for line in lines]

    assert queue() == [f"#{urgent} U (urgent)", f"#{a} A", f"#{b} B", f"#{later} W (whenever)"], queue()
    agent.call("update_task", id=b, priority="urgent")
    assert queue() == [f"#{b} B (urgent)", f"#{urgent} U (urgent)", f"#{a} A", f"#{later} W (whenever)"], queue()
    agent.call("update_task", id=later, before=urgent)
    assert queue()[-1] == f"#{later} W (whenever)", queue()
    assert "(todo, whenever)" in agent.call("get_task", id=later)
    assert "urgent, normal or whenever" in agent.refused("update_task", id=a, priority="high")
    for task in (later, b, urgent):
        agent.call("update_task", id=task, priority="normal")
    assert queue() == [f"#{a} A", f"#{b} B", f"#{later} W", f"#{urgent} U"], queue()



@case
def mcp_ask_owner(env):
    """board / Questions and Doubt: an unsure task is proposed, waits, and cannot be worked on.

    Steps: start an unsure task, try to finish it, ask badly, ask well; then start, finish, ask
    again and digest it.
    Expected: finishing names ask_owner; bad questions change nothing; the waiting task is listed
    as waiting, not as next or finished, and everything else is refused.
    """
    agent = env.agent(env.folder("Ask"))
    agent.call("add_tasks", tasks=[{"title": "Sync", "body": "", "area": "core", "unsure": True}])
    assert "#1 [core] Sync (unsure, only propose)" in agent.call("brief")
    text = agent.call("start_task", id=1)
    assert "Do not build it" in text and "A direction" not in text, text
    assert "ask_owner" in agent.refused("finish_task", id=1, summary="Built it anyway")
    good = {"question": "Which way?", "options": ["Files", "Server"]}
    assert "two to four options" in agent.refused("ask_owner", id=1, proposal="Hm", questions=[good, {"question": "?", "options": ["One"]}])
    assert "one to four" in agent.refused("ask_owner", id=1, proposal="Hm", questions=[])
    assert "proposal" in agent.refused("ask_owner", id=1, proposal=" ", questions=[good])
    assert "Hm" not in agent.call("get_task", id=1)

    agent.call("ask_owner", id=1, proposal="Files are simpler.", questions=[good])
    brief = agent.call("brief")
    assert "do not start ===\n#1 [core] Sync (notes: 1)" in brief and "=== Next ===" not in brief, brief
    assert "(1 open, 0 finished)" in brief
    text = agent.call("get_task", id=1)
    assert "agent: Files are simpler." in text and "- Which way?\n  not answered yet, offered: Files | Server" in text, text
    for tool, more in [
        ("start_task", {}), ("finish_task", {"summary": "x"}), ("ask_owner", {"proposal": "x", "questions": [good]}),
    ]:
        assert "waiting for the owner's answer" in agent.refused(tool, id=1, **more), tool
    assert "not a finished task" in agent.refused("write_digest", area="core", text="x", covers=[1])


def without_numbers(board):
    """Takes back who works on tasks, and before that, that every project counts its tasks on its own."""
    board.execute("DROP TABLE run_task")
    board.execute("DROP TABLE run")
    board.execute("ALTER TABLE project DROP COLUMN instructions")
    for column in ("agent", "agent_process", "agent_began", "agent_seen"):
        board.execute(f"ALTER TABLE task DROP COLUMN {column}")
    board.execute("DROP TRIGGER task_numbered")
    board.execute("DROP INDEX task_number")
    board.execute("ALTER TABLE task DROP COLUMN number")
    board.execute("ALTER TABLE project DROP COLUMN numbers")


@case
def mcp_numbers(env):
    """board / Numbers of tasks: every project counts from 1, and an upgraded one goes on where it was.

    Steps: add tasks to two projects in turn; work on the same number in both, from inside and by the
    name of the project; turn the board into one of the version before and add a task to each project; add a
    task as an older Shive does, without a number.
    Expected: both begin with #1; a number means the task of the addressed project; the upgrade keeps all
    numbers and counts on in each project; no number is used twice.
    """
    here, there = env.folder("Here"), env.folder("There")
    a, b = env.agent(here), env.agent(there)
    assert plan(a, "A1", "A2") == [1, 2]
    assert plan(b, "B1") == [1]
    assert plan(a, "A3") == [3]
    a.call("start_task", id=1)
    assert "(todo)" in b.call("get_task", id=1) and "B1" in b.call("get_task", id=1)
    a.call("start_task", id=1, project="There")
    a.call("add_note", task=1, text="Over there", project="There")
    a.call("finish_task", id=1, summary="Done there.", project="There")
    assert "(review)" in b.call("get_task", id=1) and "Over there" in b.call("get_task", id=1)
    assert "A1 (doing)" in a.call("get_task", id=1) and "Over there" not in a.call("get_task", id=1)
    a.call("update_task", id=3, before=2)
    assert "#3 [core] A3\n#2 [core] A2" in a.call("brief")
    b.call("write_digest", area="core", text="B.", covers=[1])
    assert "no task #2" in b.refused("get_task", id=2)
    assert "pass `project`" in env.agent(env.folder("Nowhere")).refused("get_task", id=1)

    board = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    without_numbers(board)
    board.execute("PRAGMA user_version = 12")
    a, b = env.agent(here), env.agent(there)
    # As before the change, the number is the one on the whole board: A1, A2, B1, A3.
    assert plan(b, "B2") == [4] and plan(a, "A4") == [5]
    board.execute("INSERT INTO task (project_id, title, area) SELECT id, 'Old way', 'core' FROM project WHERE name = 'There'")
    board.close()
    assert "#5 [core] Old way" in b.call("brief") and plan(b, "B3") == [6]


@case
def mcp_short(env):
    """agent-mcp / Short descriptions: a wall of text is refused before the owner has to read it.

    Steps: read the instructions; add a task with a long description, and one in a batch; correct a task
    with one; correct a longer text of the owner.
    Expected: the instructions ask for short texts; the long ones are refused with the limit and change
    nothing; a text that was longer before may stay as long.
    """
    agent = env.agent(env.folder("Short"))
    assert "two to five short sentences" in agent.send("server/discover")["result"]["instructions"]
    batch = [{"title": "Fine", "body": "\u00f3" * 1000, "area": "x"}, {"title": "Wall", "body": "y" * 1001, "area": "x"}]
    assert "1000 characters" in agent.refused("add_tasks", tasks=batch)
    assert "no board yet" in agent.call("brief")
    agent.call("add_tasks", tasks=batch[:1])
    assert "1000 characters" in agent.refused("update_task", id=1, body="y" * 1001, title="Changed")
    assert "Fine" in agent.call("get_task", id=1)
    board = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    board.execute("UPDATE task SET body = ?", ["z" * 1500])
    board.close()
    agent.call("update_task", id=1, body="w" * 1500)


@case
def mcp_skill(env):
    """board / Skill for agents without Shive: an agent in the cloud learns by itself how to work.

    Steps: share a project; read the skill; change it as an older version; put a skill of somebody
    else in its place; follow the last step of the guide in a new folder and open that with Shive.
    Expected: the skill has the name and the description that make an agent find it, and the whole
    guide; Shive renews its own one and leaves the other alone; the new folder becomes a board.
    """
    folder = env.folder("Demo")
    share(folder)
    agent = env.agent(folder)
    plan(agent, "One")
    skill = folder / ".claude" / "skills" / "shive" / "SKILL.md"
    text = skill.read_text(encoding="utf-8")
    assert text.startswith("---\nname: shive\ndescription: "), text[:60]
    assert text.endswith(files(folder)["README.md"].decode()), "one guide for both"
    for part in ("project.md", "status: review", "Only the owner accepts", "Write short", "No `.shive` yet?"):
        assert part in text, part
    skill.write_text(text.replace("Take a task", "Grab a task"), encoding="utf-8")
    agent.call("brief")
    assert skill.read_text(encoding="utf-8") == text
    skill.write_text("---\nname: shive\n---\nMine\n", encoding="utf-8")
    agent.call("brief")
    assert "Mine" in skill.read_text(encoding="utf-8")

    new = env.folder("Cloud")
    (new / ".shive" / "tasks").mkdir(parents=True)
    (new / ".shive" / "project.md").write_text("# Cloud\n\nBegan far away.\n", encoding="utf-8")
    (new / ".shive" / "tasks" / "login.md").write_text("---\nstatus: todo\narea: ui\n---\n# Login\n\nWith a name.\n", encoding="utf-8")
    brief = env.agent(new).call("brief")
    assert "Began far away." in brief and "#1 [ui] Login" in brief, brief


@case
def mcp_upgrade(env):
    """board / Open to newer versions: a board of the previous version is upgraded with its tasks.

    Steps: turn a board back into the previous version by removing what this one added; open it.
    Expected: its task is there with a normal priority, and all new features work on it.
    """
    folder = env.folder("Old")
    plan(env.agent(folder), "Kept")
    board = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    without_numbers(board)
    for column in ("priority", "unsure", "remember", "done_at", "archived_at", "handed", "worktree", "outside"):
        board.execute(f"ALTER TABLE task DROP COLUMN {column}")
    board.execute("DROP TABLE question")
    board.execute("DROP TABLE area")
    board.execute("DROP TABLE file")
    for column in ("hidden", "shared"):
        board.execute(f"ALTER TABLE project DROP COLUMN {column}")
    board.execute("ALTER TABLE note DROP COLUMN position")
    board.execute("PRAGMA user_version = 2")
    board.close()
    agent = env.agent(folder)
    assert "=== Next ===\n#1 [core] Kept\n" in agent.call("brief")
    agent.call("update_task", id=1, priority="whenever")
    agent.call("ask_owner", id=1, proposal="P", questions=[{"question": "Q", "options": ["1", "2"]}])
    assert "Q" in agent.call("get_task", id=1)


@case
def mcp_upgrade_order(env):
    """board / Priority: cards stay where they were when a board that was sorted by priority is upgraded.

    Steps: turn the board into one of the version before, with priorities against its positions; open
    it; make all tasks normal.
    Expected: the tasks are in the order in which the older version showed them.
    """
    folder = env.folder("Sorted")
    plan(env.agent(folder), "Later", "First", "Second", "Now")
    board = sqlite3.connect(env.home / "shive.db", isolation_level=None)
    board.execute("UPDATE task SET priority = CASE title WHEN 'Later' THEN -1 WHEN 'Now' THEN 1 ELSE 0 END")
    # The version before the one that stopped sorting.
    without_numbers(board)
    board.execute("DROP TABLE file")
    board.execute("ALTER TABLE project DROP COLUMN shared")
    board.execute("ALTER TABLE task DROP COLUMN worktree")
    board.execute("ALTER TABLE task DROP COLUMN outside")
    board.execute("PRAGMA user_version = 8")
    board.close()
    agent = env.agent(folder)
    for task in (1, 4):
        agent.call("update_task", id=task, priority="normal")
    queue = agent.call("brief").split("=== Next ===\n")[1]
    assert queue.startswith("#4 [core] Now\n#2 [core] First\n#3 [core] Second\n#1 [core] Later"), queue


@case
def mcp_areas(env):
    """agent-mcp / Known areas: an area stays known when its last task leaves it.

    Steps: move the only task of an area to another one; write a digest for a third.
    Expected: brief lists all three, each once.
    """
    agent = env.agent(env.folder("Areas"))
    [task] = plan(agent, "Moves", area="ui")
    agent.call("update_task", id=task, area=" Core  Parts ")
    agent.call("write_digest", area="docs", text="All about docs.")
    areas = agent.call("brief").split("full digest) ===\n")[1].splitlines()[:3]
    assert areas == ["core parts (1 open, 0 finished)", "docs (0 open, 0 finished): All about docs.", "ui (0 open, 0 finished)"], areas


@case
def mcp_search(env):
    """agent-mcp / Search: finds words anywhere in a task, ignoring the case of Polish letters.

    Steps: search for words in titles and notes; finish the newest of twelve alike tasks with a long outcome.
    Expected: ten short hits, open tasks before the finished newer one, and the number of those left out.
    """
    agent = env.agent(env.folder("Find"))
    first, second = plan(agent, "Żółta łódź", "Inne")
    agent.call("add_note", task=second, text="Zobacz ŹRÓDŁO danych")
    assert f"#{first}" in agent.call("search", query="żÓŁTA łÓdź")
    assert f"#{second}" in agent.call("search", query="źródło inne")
    assert agent.call("search", query="brak") == "Nothing found."

    plan(agent, *[f"Lista {i}" for i in range(12)])
    agent.call("finish_task", id=14, summary="Lista gotowa. " + "x" * 200)
    hits = agent.call("search", query="lista").splitlines()
    assert hits[0].startswith("#13 ") and len(hits) == 11 and hits[-1] == "... 2 more", hits
    [done] = [line for line in agent.call("search", query="lista gotowa").splitlines()]
    assert len(done) < 130 and done.endswith("... (review)"), done


@case
def mcp_language(env):
    """agent-mcp / Language: agents follow the conversation, and content stays as written.

    Expected: the instructions tie board content to the language of the conversation; a Polish
    task comes back unchanged between English headings.
    """
    agent = env.agent(env.folder("Lang"))
    assert "language the owner speaks with you" in agent.send("server/discover")["result"]["instructions"]
    [task] = plan(agent, "Dodać eksport żółtych zadań")
    assert f"=== Next ===\n#{task} [core] Dodać eksport żółtych zadań" in agent.call("brief")


def repository(env, name, *worktrees):
    """Creates a repository and its linked worktrees, given by their paths relative to it."""
    main = env.path / name
    git = lambda *args: subprocess.run(  # noqa: E731
        ["git", "-c", "user.name=e2e", "-c", "user.email=e2e@localhost", *args], check=True, capture_output=True
    )
    git("init", str(main))
    git("-C", str(main), "commit", "--allow-empty", "-m", "start")
    linked = [(main / path).resolve() for path in worktrees]
    for path in linked:
        git("-C", str(main), "worktree", "add", str(path))
    return main, *linked


@case
def mcp_worktree(env):
    """agent-mcp / Project identity: a linked worktree and a subfolder share the main board."""
    main, feature = repository(env, "Main", ".worktrees/feature")
    (main / "src").mkdir()
    [task] = plan(env.agent(main), "Shared")
    assert f"#{task}" in env.agent(feature).call("brief")
    assert f"#{task}" in env.agent(main / "src").call("brief")


@case
def mcp_task_worktree(env):
    """agent-mcp / Worktree of a task, board / Worktree of a task: the board knows where a task is worked on.

    Steps: start tasks from a server in the main checkout without a worktree, with one, and with folders
    that do not belong to the project; name the worktree later, by a subfolder and in another spelling;
    finish, remove the worktree; release and start again elsewhere; start from a server in a worktree,
    also a task of another project.
    Expected: only a named folder or the linked worktree of the server is recorded, always as the top
    folder of the checkout; otherwise the answer asks for it; wrong folders change nothing; the last
    start counts.
    """
    main, export, outside = repository(env, "Main", ".worktrees/export", "../Outside")
    (export / "src").mkdir()
    agent = env.agent(main)
    first, second, third, fourth = plan(agent, "First", "Second", "Third", "Fourth")
    hint = "`worktree` in update_task"
    known = lambda task: re.findall("^Worktree: (.*)$", agent.call("get_task", id=task), re.MULTILINE)  # noqa: E731

    assert hint in agent.call("start_task", id=first)
    assert known(first) == []
    other = env.folder("Other")
    for wrong in (str(other), ".worktrees/export", str(main / "missing"), ""):
        assert "full path" in agent.refused("start_task", id=second, worktree=wrong), wrong
        assert "full path" in agent.refused("update_task", id=first, worktree=wrong, title="Changed"), wrong
    assert "(todo)" in agent.call("get_task", id=second)
    assert "First (doing)" in agent.call("get_task", id=first) and known(first) == []

    agent.call("update_task", id=first, worktree=str(export / "src"))
    assert known(first) == [str(export)]
    agent.call("update_task", id=first, worktree=str(main))
    assert known(first) == [str(main)]
    agent.call("update_task", id=first, worktree=str(export).upper().replace("\\", "/"))
    assert known(first) == [str(export)]
    agent.call("update_task", id=first, body="Changed")
    agent.call("finish_task", id=first, summary="Done.")
    shutil.rmtree(export)
    assert known(first) == [str(export)]

    answer = agent.call("start_task", id=second, worktree=str(outside))
    assert f"Worktree: {outside}\n" in answer and hint not in answer
    agent.call("update_task", id=second, release=True)
    assert known(second) == [str(outside)]
    assert hint in agent.call("start_task", id=second)
    assert known(second) == []

    inside = env.agent(outside)
    assert hint not in inside.call("start_task", id=third)
    assert known(third) == [str(outside)]
    inside.call("start_task", id=fourth, worktree=str(main))
    assert known(fourth) == [str(main)]
    [foreign] = plan(env.agent(other), "Foreign")
    assert hint in inside.call("start_task", id=foreign, project="Other")
    assert "Worktree" not in agent.call("get_task", id=foreign, project="Other")


@case
def mcp_system_folder(env):
    """agent-mcp / Project identity: a client started in System32 must name the project.

    Expected: writing without `project` is refused with a hint; with a folder path it works.
    """
    agent = env.agent(r"C:\Windows\System32")
    tasks = [{"title": "T", "body": "", "area": "a"}]
    assert "Pass `project`" in agent.refused("add_tasks", tasks=tasks)
    agent.call("add_tasks", tasks=tasks, project=str(env.folder("Named")))
    assert "# Named" in agent.call("brief", project="named")
    assert "Known: Named" in agent.refused("brief", project="other")


@case
def mcp_protocol(env):
    """agent-mcp / Protocol: both protocol eras, prompts, and clean errors."""
    modern = env.agent(env.folder("P"))
    discover = modern.send("server/discover")["result"]
    assert discover["supportedVersions"] == ["2026-07-28"] and discover["resultType"] == "complete"
    listed = modern.send("tools/list")["result"]
    assert len(listed["tools"]) == 10 and listed["cacheScope"] == "public"
    assert modern.send("tools/list", version="1900-01-01")["error"]["code"] == -32022
    assert modern.send("nope")["error"]["code"] == -32601
    assert modern.send("tools/call", {"name": "nope"})["error"]["code"] == -32602
    prompt = modern.send("prompts/get", {"name": "plan", "arguments": {"goal": "Export"}})["result"]
    assert "on the Shive board: Export" in prompt["messages"][0]["content"]["text"]

    legacy = env.agent(env.path / "P", modern=False)
    hello = legacy.send("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}})["result"]
    assert hello["protocolVersion"] == "2025-06-18" and "brief" in hello["instructions"]
    legacy.raw('{"jsonrpc":"2.0","method":"notifications/initialized"}')
    assert "resultType" not in legacy.send("tools/list")["result"]
    legacy.raw("not json")
    assert '"code":-32700' in legacy.process.stdout.readline()


@case
def mcp_budget(env):
    """agent-mcp / Budgets: a big board stays cheap in tokens and memory.

    Steps: 300 long tasks in 6 areas, 240 finished, then brief.
    Expected: tool list under 4 800 characters, brief under 6 000 characters, ten hits under 2 200, private memory of the
    server under 5 MB.
    """
    agent = env.agent(env.folder("Big"))
    schema = len(str(agent.send("tools/list")["result"]["tools"]))
    idle = memory_mb(agent.process)
    for area in "abcdef":
        ids = plan(agent, *[f"Task {i} of a reasonably descriptive length " + "x" * 40 for i in range(50)], area=area)
        for task in ids[:40]:
            agent.call("finish_task", id=task, summary="Result of the task in one sentence. " * 20)
    brief = len(agent.call("brief"))
    found = agent.call("search", query="result")
    assert found.endswith("... 230 more\n") and len(found) < 2200, found
    busy = memory_mb(agent.process)
    report = (
        f"tools {schema} chars, brief {brief} chars, "
        f"private idle {idle[0]:.1f} MB / after load {busy[0]:.1f} MB, working set {busy[1]:.1f} MB"
    )
    assert schema < 4800 and brief < 6000 and busy[0] < 5, report
    return report


def share(folder, name="Demo"):
    """What a folder looks like that brings its tasks along."""
    (folder / ".shive").mkdir()
    (folder / ".shive" / "project.md").write_text(f"# {name}\n", encoding="utf-8")


def files(folder):
    root = folder / ".shive"
    return {file.relative_to(root).as_posix(): file.read_bytes() for file in root.rglob("*") if file.is_file()}


def carry(source, target):
    """Copies the project as Git or an archive would: files that are gone are gone there too."""
    shutil.rmtree(target / ".shive", ignore_errors=True)
    shutil.copytree(source / ".shive", target / ".shive")
    time.sleep(3.2)


TRICKY = (
    "## Goal\n\n---\nstatus: done\n---\n\n## Outcome <!-- shive -->\n\nnot the outcome <!-- \\shive -->\n\n"
    "```\n\tcode  \n```\n\n### Options\n- za\u017c\u00f3\u0142\u0107 \u2705"
)


@case
def mcp_folder_round_trip(env):
    """board / Tasks in the project folder: nothing is lost between two boards.

    Steps: a folder with `.shive` gets tasks with tricky texts, a question, notes, an outcome, a
    digest and an overview; it is copied to a board where another project has the first numbers, changed
    there, and copied back.
    Expected: both boards say the same with the same numbers, the files keep their names, and reading changes no byte.
    """
    here = env.folder("Demo")
    share(here)
    a = env.agent(here)
    ids = plan(a, 'Say "hi"', "Fix [x](y) # now", "Third")
    a.call("update_task", id=ids[0], body=TRICKY)
    a.call("add_note", task=ids[0], text=TRICKY)
    a.call("add_note", text="Rule\n\n- one")
    a.call("start_task", id=ids[1])
    a.call("finish_task", id=ids[1], summary=TRICKY, files=["src/a.rs - x", "- odd"])
    a.call("ask_owner", id=ids[2], proposal="Red.", questions=[{"question": "Which?", "options": ["Red", "Blue"]}])
    a.call("write_digest", text="Overview\n\n# Big", area="")
    a.call("write_digest", text="All about con.", area="con/io: x", covers=[])
    written = files(here)
    assert {f"tasks/{n}.md" for n in ids} < set(written), sorted(written)
    a.call("brief")
    env.agent(here).call("brief")
    assert files(here) == written, "reading writes nothing"

    other = env.another()
    busy = other.agent(other.folder("Busy"))
    plan(busy, "One", "Two")
    there = other.folder("Copy")
    carry(here, there)
    b = other.agent(there)
    brief = b.call("brief")
    assert "Overview" in brief and "Rule" in brief, brief
    assert files(there) == written, "loading writes nothing"
    numbers = {title: int(re.search(r"#(\d+) \[core\] " + re.escape(title), b.call("search", query=title.split()[0])).group(1))
               for title in ('Say "hi"', "Fix [x](y) # now", "Third")}
    assert list(numbers.values()) == ids, numbers
    renumbered = lambda agent, number: re.sub(r"^#\d+", "#", agent.call("get_task", id=number))
    for title, mine in zip(numbers, ids):
        assert renumbered(b, numbers[title]) == renumbered(a, mine), title
    b.call("start_task", id=numbers['Say "hi"'])
    b.call("finish_task", id=numbers['Say "hi"'], summary="Said.")
    [new] = plan(b, "From afar")
    assert f"tasks/{new}.md" in files(there) and "tasks/1.md" in files(there)

    carry(there, here)
    after = files(here)
    assert "Said." in a.call("get_task", id=ids[0])
    assert "From afar" in a.call("get_task", id=new)
    assert files(here) == after == files(there)


@case
def mcp_folder_both_sides(env):
    """board / Changes on both sides: each side keeps what only it has changed.

    Steps: while `.shive` is away the board changes a description and gets a note; the folder
    comes back with another description and an outcome.
    Expected: the description of the file, the outcome and both notes, one with the old text.
    """
    folder = env.folder("Demo")
    share(folder)
    agent = env.agent(folder)
    [task, idle] = plan(agent, "Both", "Idle")
    idle_file = files(folder)[f"tasks/{idle}.md"]
    away = folder / "away"
    (folder / ".shive").rename(away)
    agent.call("update_task", id=task, body="From the board")
    agent.call("add_note", task=task, text="My note")
    assert not (folder / ".shive").exists(), "a folder that is gone is not made again"
    file = away / "tasks" / f"{task}.md"
    text = file.read_text(encoding="utf-8")
    file.write_text(
        text.replace("Do Both", "From the file") + "\n## Outcome <!-- shive -->\n\nReady\n", encoding="utf-8", newline="\r\n"
    )
    away.rename(folder / ".shive")
    seen = agent.call("get_task", id=task)
    for part in ("From the file", "From the board", "My note", "Ready"):
        assert part in seen, (part, seen)
    assert seen.index("From the file") < seen.index("From the board")
    now = files(folder)
    assert b"My note" in now[f"tasks/{task}.md"] and now[f"tasks/{idle}.md"] == idle_file
    assert now[f"tasks/{task}.md"].count(b"\n") == now[f"tasks/{task}.md"].count(b"\r\n"), "line ends stay"


@case
def mcp_folder_missing(env):
    """board / Files that disappear: a missing file deletes its task, a missing folder nothing.

    Steps: remove one task file, wait, call brief; put it back; then remove the whole folder.
    Expected: the task is gone, returns with its number, and the board survives the folder.
    """
    folder = env.folder("Demo")
    share(folder)
    agent = env.agent(folder)
    first, second = plan(agent, "Stays", "Leaves")
    file = folder / ".shive" / "tasks" / f"{second}.md"
    text = file.read_bytes()
    file.unlink()
    assert "Leaves" in agent.call("brief"), "Git may just be replacing it"
    time.sleep(3.2)
    assert "Leaves" not in agent.call("brief")
    assert b"Leaves" not in files(folder)["project.md"]
    file.write_bytes(text)
    assert f"#{second} [core] Leaves" in agent.call("brief")
    shutil.rmtree(folder / ".shive")
    time.sleep(3.2)
    brief = agent.call("brief")
    assert "Stays" in brief and "Leaves" in brief
    assert not (folder / ".shive").exists()


@case
def mcp_folder_many(env):
    """board / Changes on both sides: several processes write the same folder at once.

    Steps: six agents add ten tasks each to one shared project at the same time.
    Expected: 60 tasks on the board, a file for each, all of them listed once.
    """
    folder = env.folder("Demo")
    share(folder)
    agents = [env.agent(folder) for _ in range(6)]
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        for work in [pool.submit(lambda a, n: [plan(a, f"T{n}-{i}") for i in range(10)], a, n) for n, a in enumerate(agents)]:
            work.result()
    agents[0].call("brief")
    now = files(folder)
    assert len([name for name in now if name.startswith("tasks/")]) == 60, sorted(now)
    assert now["project.md"].count(b"](tasks/") == 60
    assert not [name for name in now if name.endswith(".tmp")]


@case
def mcp_folder_not_wanted(env):
    """desktop-app / Option for the project folder: without `.shive` nothing is made.

    Steps: plan and finish a task in an ordinary project.
    Expected: its folder stays as it was.
    """
    folder = env.folder("Demo")
    agent = env.agent(folder)
    [task] = plan(agent, "Plain")
    agent.call("start_task", id=task)
    agent.call("finish_task", id=task, summary="Done.")
    assert not (folder / ".shive").exists()


@case
def mcp_first_start(env):
    """board / One local board: several agents may be the first ones at the same moment.

    Steps: eight times, six new processes on a computer without a board add a task at once.
    Expected: every call succeeds and all six tasks are there.
    """
    for _ in range(8):
        fresh = env.another()
        folder = fresh.folder("Demo")
        agents = [fresh.agent(folder) for _ in range(6)]
        with concurrent.futures.ThreadPoolExecutor(6) as pool:
            numbers = [number for [number] in pool.map(lambda agent: plan(agent, "Start"), agents)]
        assert sorted(numbers) == [1, 2, 3, 4, 5, 6], numbers


def by_hand(folder, name, change):
    """Changes a file of `.shive` as an agent without Shive would, and returns its path."""
    file = folder / ".shive" / name
    file.write_text(change(file.read_text(encoding="utf-8") if file.exists() else ""), encoding="utf-8")
    return file


@case
def mcp_folder_by_hand(env):
    """board / Folder for agents without Shive, Rules for files: files written by hand keep the rules.

    Steps: by hand finish a task without the marks, call one done, one reviewed without an outcome, ask in
    one, leave out fields in one and add an unknown one, and add a task under a name.
    Expected: only what has an outcome waits for the owner, nothing is accepted, the question is asked,
    the unknown field stays, and the new task has a number and a file named after it.
    """
    folder = env.folder("Demo")
    share(folder)
    agent = env.agent(folder)
    finished, done, empty, asked, bare, own = plan(agent, "Finished", "Called done", "Empty", "Asked", "Bare", "Own")
    guide = files(folder)["README.md"].decode()
    assert "Only the owner accepts" in guide and len(guide) < 4200, len(guide)
    agent.call("update_task", id=own, body="Text\n\n## Outcome\n\nof its own")
    task = "tasks/{}.md".format
    status = lambda text, value: text.replace("status: todo", f"status: {value}")
    by_hand(folder, task(finished), lambda t: status(t, "In review") + "\n## Outcome\n\nExports CSV.\n\n## Files\n\n- src/a.rs - x\n")
    by_hand(folder, task(done), lambda t: status(t, "done") + "\n## Outcome <!-- shive -->\n\nAll there.\n")
    by_hand(folder, task(empty), lambda t: status(t, "review"))
    by_hand(folder, task(asked), lambda t: status(t, "doing") + "\n## Question\n\nWhich?\n\n### Options\n\n- Red\n- Blue\n")
    by_hand(folder, task(bare), lambda t: "---\r\ncolour: red\r\n---\r\n# Bare\r\n\r\nShorter")
    by_hand(folder, task(own), lambda t: t.replace("Text", "Longer text"))
    by_hand(folder, "tasks/export-as-xlsx.md", lambda t: "# Export as XLSX\n\nLike CSV.\n")
    brief = agent.call("brief")
    get = lambda number: agent.call("get_task", id=number)
    head = lambda number: get(number).splitlines()[0]
    assert "(review)" in head(finished) and "Exports CSV." in get(finished) and "src/a.rs - x" in get(finished), get(finished)
    assert "(review)" in head(done) and "status: review" in files(folder)[task(done)].decode()
    assert "(doing)" in head(empty), get(empty)
    assert "Which?" in get(asked) and "Blue" in get(asked)
    assert "Which?" not in get(asked).split("Blue")[1]
    assert "[core]" in head(bare) and "Shorter" in get(bare)
    assert "of its own" in get(own) and "(todo)" in head(own), "a heading of the text is no outcome"
    now = files(folder)
    assert b"colour: red" in now[task(bare)]
    [new] = [int(n) for n in re.findall(r"#(\d+) \[general\] Export as XLSX", brief)]
    assert task(new) in now and "tasks/export-as-xlsx.md" not in now and b"Export as XLSX" in now["project.md"]
    agent.call("brief")
    assert files(folder) == now, "nothing is written twice"


@case
def mcp_folder_conflict(env):
    """board / Files that cannot be understood: a conflict of Git waits for its repair.

    Steps: put the marks of a conflict into a task file and nothing into another; change both tasks on the
    board; repair the files.
    Expected: until then the files stay and the board keeps the tasks; afterwards both are joined.
    """
    folder = env.folder("Demo")
    share(folder)
    agent = env.agent(folder)
    [first, second] = plan(agent, "First", "Second")
    good = files(folder)
    file = by_hand(folder, f"tasks/{first}.md", lambda t: t.replace("Do First", "<<<<<<< ours\nA\n=======\nB\n>>>>>>> theirs"))
    empty = by_hand(folder, f"tasks/{second}.md", lambda t: "\n")
    broken = file.read_bytes()
    time.sleep(3.2)
    agent.call("add_note", task=first, text="Note one")
    agent.call("add_note", task=second, text="Note two")
    assert "Do First" in agent.call("get_task", id=first) and "Do Second" in agent.call("get_task", id=second)
    assert file.read_bytes() == broken and empty.read_text() == "\n"
    file.write_bytes(good[f"tasks/{first}.md"].replace(b"Do First", b"B"))
    empty.write_bytes(good[f"tasks/{second}.md"])
    assert "\nB" in agent.call("get_task", id=first)
    now = files(folder)
    assert b"Note one" in now[f"tasks/{first}.md"] and b"Note two" in now[f"tasks/{second}.md"]
