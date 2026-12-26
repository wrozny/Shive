"""Scenarios played by agents over MCP."""

import subprocess
import threading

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
    assert brief.index("## Next") < brief.index(f"#{second} [core] Build printer")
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
    queue = agent.call("brief").split("## Next\n")[1]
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
def mcp_search(env):
    """agent-mcp / Search: finds words anywhere in a task, ignoring the case of Polish letters."""
    agent = env.agent(env.folder("Find"))
    first, second = plan(agent, "Żółta łódź", "Inne")
    agent.call("add_note", task=second, text="Zobacz ŹRÓDŁO danych")
    assert f"#{first}" in agent.call("search", query="żÓŁTA łÓdź")
    assert f"#{second}" in agent.call("search", query="źródło inne")
    assert agent.call("search", query="brak") == "Nothing found."


@case
def mcp_language(env):
    """agent-mcp / Language: agents follow the conversation, and content stays as written.

    Expected: the instructions tie board content to the language of the conversation; a Polish
    task comes back unchanged between English headings.
    """
    agent = env.agent(env.folder("Lang"))
    assert "language the owner speaks with you" in agent.send("server/discover")["result"]["instructions"]
    [task] = plan(agent, "Dodać eksport żółtych zadań")
    assert f"## Next\n#{task} [core] Dodać eksport żółtych zadań" in agent.call("brief")


@case
def mcp_worktree(env):
    """agent-mcp / Project identity: a linked worktree and a subfolder share the main board."""
    main = env.path / "Main"
    git = lambda *args: subprocess.run(  # noqa: E731
        ["git", "-c", "user.name=e2e", "-c", "user.email=e2e@localhost", *args], check=True, capture_output=True
    )
    git("init", str(main))
    git("-C", str(main), "commit", "--allow-empty", "-m", "start")
    git("-C", str(main), "worktree", "add", str(main / ".worktrees" / "feature"))
    (main / "src").mkdir()
    [task] = plan(env.agent(main), "Shared")
    assert f"#{task}" in env.agent(main / ".worktrees" / "feature").call("brief")
    assert f"#{task}" in env.agent(main / "src").call("brief")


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
    assert len(listed["tools"]) == 9 and listed["cacheScope"] == "public"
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
    Expected: tool list under 5 000 characters, brief under 6 000 characters, private memory of the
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
    agent.call("search", query="result")
    busy = memory_mb(agent.process)
    report = (
        f"tools {schema} chars, brief {brief} chars, "
        f"private idle {idle[0]:.1f} MB / after load {busy[0]:.1f} MB, working set {busy[1]:.1f} MB"
    )
    assert schema < 5000 and brief < 6000 and busy[0] < 5, report
    return report
