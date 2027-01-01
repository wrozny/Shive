"""Plays Claude Code or Codex for `cases_delegate.py`: the same options and answers, without a model.

Every conversation leaves `<program>-<n>.json` beside this file with its options, folder and prompt. It then
works until a file `go` appears there, whose text says how it ends: `well` or a reason to fail. Until then it
says the lines of every file `more` that appears, and removes it.
"""

import json
import os
import pathlib
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).parent
EFFORTS = ["low", "high", "xhigh"]
VERSION = os.environ.get("STAND_IN_VERSION", "0.163.0")


def say(event):
    print(json.dumps(event), flush=True)


def claude_models():
    request = json.loads(sys.stdin.readline())
    assert request["request"]["subtype"] == "initialize"
    names = {"opus": "Opus 5.6", "sonnet": "Sonnet 5.6", "claude-opus-5-5": "Opus 5.5", "claude-haiku-4-5": "Haiku 4.5"}
    full = {"opus": "claude-opus-5-6", "sonnet": "claude-sonnet-5-6"}
    models = [{"value": "default", "resolvedModel": "claude-opus-5-6", "displayName": "Default (recommended)"}]
    for value, name in names.items():
        efforts = {} if "Haiku" in name else {"supportedEffortLevels": EFFORTS}
        models.append({"value": value, "resolvedModel": full.get(value, value), "displayName": name, **efforts})
    say({"type": "control_response", "response": {"subtype": "success", "response": {"models": models}}})


def codex_models():
    if (HERE / "no-models").exists():
        return
    names = ["GPT-Hidden", "GPT-6.1-Sol", "GPT-6-Astra", "GPT-6-Sol", "GPT-6-Luna"]
    if VERSION != "0.163.0" or (HERE / "new-models").exists():
        names.insert(0, "GPT-6.3-Astra")
    say({"models": [
        {"slug": name.lower(), "display_name": name, "visibility": "hide" if "Hidden" in name else "list",
         "supported_reasoning_levels": [{"effort": effort} for effort in EFFORTS]}
        for name in names
    ]})


class Board:
    """The MCP server that Shive has named for this conversation."""

    def __init__(self, config):
        server = json.loads(pathlib.Path(config).read_text(encoding="utf-8"))["mcpServers"]["shive"]
        self.process = subprocess.Popen(
            [server["command"]], env={**os.environ, **server["env"]}, encoding="utf-8",
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        )
        self.ask("initialize", {"protocolVersion": "2025-06-18", "clientInfo": {"name": "claude-code"}})

    def ask(self, method, params):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}) + "\n")
        self.process.stdin.flush()
        return json.loads(self.process.stdout.readline())["result"]

    def call(self, tool, **arguments):
        return self.ask("tools/call", {"name": tool, "arguments": arguments})["content"][0]["text"]


def converse(program, options):
    prompt = sys.stdin.read()
    number = len(list(HERE.glob(f"{program}-*.json"))) + 1
    record = {"options": options, "folder": os.getcwd(), "prompt": prompt, "version": VERSION}
    partial = HERE / f"{program}.partial"
    partial.write_text(json.dumps(record), encoding="utf-8")
    partial.rename(HERE / f"{program}-{number}.json")
    board = None
    if program == "claude":
        say({"type": "system", "subtype": "init", "session_id": "s"})
        board = Board(options[options.index("--mcp-config") + 1])
        if "What the owner wants now" in prompt and "add_tasks" in prompt:
            board.call("add_tasks", tasks=[{"title": "Made by the agent", "body": "", "area": "core"}])
            board.call("start_task", id=3)
        say({"type": "assistant", "message": {"content": [{"type": "text", "text": "Reading the board"}]}})
    else:
        say({"type": "thread.started", "thread_id": "thread-7"})
        say({"type": "turn.started"})
        say({"type": "item.completed", "item": {"type": "agent_message", "text": "Reading the board"}})
    # A scenario that fails never lets it go.
    deadline = time.time() + 40
    while not (HERE / "go").exists():
        if time.time() > deadline:
            sys.exit("nobody let me go")
        if (HERE / "more").exists():
            sys.stdout.write((HERE / "more").read_text(encoding="utf-8"))
            sys.stdout.flush()
            (HERE / "more").unlink()
        time.sleep(0.05)
    end = (HERE / "go").read_text()
    if board:
        board.process.stdin.close()
        say({"type": "result", "is_error": end != "well", "result": "All done." if end == "well" else end})
    elif end == "well":
        say({"type": "item.completed", "item": {"type": "agent_message", "text": "All done."}})
        say({"type": "turn.completed"})
    else:
        say({"type": "turn.failed", "error": {"message": end}})


def main():
    program, *options = sys.argv[1:]
    if options == ["--version"]:
        print(f"{program}-cli {VERSION}")
    elif options == ["exec", "--help"]:
        print("  -c, --config <key=value>" + ("" if VERSION == "0.163.0" else "\n      --effort <LEVEL>"))
    elif options[0] == "archive":
        (HERE / "archived").write_text(options[1])
    elif options[:2] == ["debug", "models"]:
        codex_models()
    elif "--safe-mode" in options:
        claude_models()
    else:
        converse(program, options)


main()
