"""Shared pieces of the E2E suite: case registry, isolated boards, MCP and window drivers, memory."""

import base64
import ctypes
import json
import os
import pathlib
import random
import socket
import subprocess
import tempfile
import time
import urllib.request
from ctypes import wintypes

REPO = pathlib.Path(__file__).resolve().parents[2]
BIN = pathlib.Path(os.environ.get("SHIVE_BIN", REPO / "target" / "release")).resolve()
GUI = pathlib.Path(os.environ.get("SHIVE_GUI", REPO / "target" / "debug" / "shive.exe"))
CASES = {}


def case(function):
    """Registers a scenario. Its docstring states requirement, steps and expected result."""
    assert function.__doc__, f"{function.__name__} needs a docstring"
    CASES[function.__name__] = function
    return function


class Env:
    """Private board and project folders of one scenario, removed when it ends."""

    def __init__(self):
        self._dir = tempfile.TemporaryDirectory(prefix="shive-e2e-")
        self.path = pathlib.Path(self._dir.name).resolve()
        self.home = self.path / "home"
        self._children = []

    def folder(self, name, git=True):
        folder = self.path / name
        (folder / ".git" if git else folder).mkdir(parents=True)
        return folder

    def variables(self, **extra):
        return {**os.environ, "SHIVE_HOME": str(self.home), **extra}

    def spawn(self, command, **options):
        child = subprocess.Popen(command, **options)
        self._children.append(child)
        return child

    def agent(self, cwd, modern=True):
        return Agent(self, cwd, modern)

    def window(self, visible=False):
        return Window(self, visible)

    def close(self):
        for child in self._children:
            if child.poll() is None:
                child.kill()
            child.wait()
            for pipe in (child.stdin, child.stdout):
                if pipe:
                    pipe.close()
        self._dir.cleanup()


def free_port():
    """A free port below the ephemeral range, where a client could connect to itself."""
    while True:
        port = random.randrange(20000, 45000)
        with socket.socket() as probe:
            try:
                probe.bind(("127.0.0.1", port))
                return port
            except OSError:
                continue


class ToolError(Exception):
    """The tool answered with isError."""


class Agent:
    """MCP client talking to its own shive-mcp process, as a coding agent would."""

    def __init__(self, env, cwd, modern):
        self.modern = modern
        self._id = 0
        self.process = env.spawn(
            [str(BIN / "shive-mcp.exe")],
            cwd=cwd, env=env.variables(), encoding="utf-8",
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        )

    def send(self, method, params=None, version="2026-07-28"):
        """Sends one request and returns the raw reply."""
        self._id += 1
        params = dict(params or {})
        if self.modern:
            params["_meta"] = {
                "io.modelcontextprotocol/protocolVersion": version,
                "io.modelcontextprotocol/clientCapabilities": {},
            }
        self.raw(json.dumps({"jsonrpc": "2.0", "id": self._id, "method": method, "params": params}))
        reply = json.loads(self.process.stdout.readline())
        assert reply["id"] == self._id, reply
        return reply

    def raw(self, line):
        self.process.stdin.write(line + "\n")
        self.process.stdin.flush()

    def call(self, tool, **arguments):
        """Calls a tool and returns its text."""
        result = self.send("tools/call", {"name": tool, "arguments": arguments})["result"]
        text = result["content"][0]["text"]
        if result["isError"]:
            raise ToolError(text)
        return text

    def refused(self, tool, **arguments):
        """Calls a tool that must fail and returns the explanation."""
        try:
            text = self.call(tool, **arguments)
        except ToolError as error:
            return str(error)
        raise AssertionError(f"{tool} should have been refused, got: {text}")


def close_window(process):
    """Closes the top-level window of a process the way the owner does."""
    user32, closed = ctypes.windll.user32, []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(window, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        # Windows without a title belong to the window library, not to the owner.
        if owner.value == process.pid and user32.IsWindowVisible(window) and user32.GetWindowTextLengthW(window):
            closed.append(user32.PostMessageW(window, 0x0010, 0, 0))  # WM_CLOSE
        return True

    user32.EnumWindows(visit, 0)
    assert closed, "the process has no visible window"


class _Counters(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD)] + [
        (name, ctypes.c_size_t)
        for name in (
            "PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage", "QuotaPagedPoolUsage",
            "QuotaPeakNonPagedPoolUsage", "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage", "PrivateUsage",
        )
    ]


def memory_mb(process):
    """(private memory, working set) of a running process in MB."""
    counters = _Counters(cb=ctypes.sizeof(_Counters))
    query = ctypes.windll.psapi.GetProcessMemoryInfo
    query.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]
    assert query(int(process._handle), ctypes.byref(counters), counters.cb), ctypes.WinError()
    return counters.PrivateUsage / 2**20, counters.WorkingSetSize / 2**20


class Window:
    """The desktop app without a display, driven through the test server built into Slint.

    Elements are found by accessible name, so every scenario also checks accessibility.
    """

    RETURN, ESCAPE, CONTROL = "\n", "\x1b", "\x11"

    def __init__(self, env, visible):
        port = free_port()
        self.url = f"http://127.0.0.1:{port}/mcp"
        extra = {"SLINT_MCP_PORT": str(port), "SHIVE_LANG": "en"}
        if not visible:
            extra["SLINT_BACKEND"] = "headless-software"
        self.process = env.spawn([str(GUI)], env=env.variables(**extra), stderr=subprocess.DEVNULL)
        self.handle = self.wait(lambda: self.tool("list_windows")["windowHandles"][0])
        self.root = self.tool("get_window_properties", windowHandle=self.handle)["rootElementHandle"]
        self.wait(lambda: not self.all("Loading…"))

    def tool(self, name, **arguments):
        body = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}
        headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        request = urllib.request.Request(self.url, json.dumps(body).encode(), headers)
        with urllib.request.urlopen(request, timeout=10) as response:
            result = json.loads(response.read())["result"]
        if result.get("isError"):
            raise ToolError(result["content"][0]["text"])
        for part in result["content"]:
            if part["type"] == "image":
                return base64.b64decode(part["data"])
        return json.loads(result["content"][0]["text"])

    def wait(self, probe, seconds=8):
        """Returns the first truthy result of `probe`."""
        deadline = time.time() + seconds
        while True:
            try:
                if result := probe():
                    return result
                problem = "never became true"
            except (OSError, LookupError, ToolError) as error:
                problem = repr(error)
            if time.time() > deadline:
                raise AssertionError(f"timed out: {problem}")
            time.sleep(0.05)

    def all(self, label, role=None, within=None):
        """Properties of all elements with this accessible name, inside a column if given."""
        query = [{"matchDescendants": True}, {"matchElementAccessibleLabel": label}]
        found = self.tool("query_element_descendants", elementHandle=self.root, queryStack=query, findAll=True)
        handles = {tuple(sorted(h.items())): h for h in found.get("elementHandles", [])}
        elements = [{**self.tool("get_element_properties", elementHandle=h), "handle": h} for h in handles.values()]
        elements = [e for e in elements if role in (None, e.get("accessibleRole"))]
        if within:
            spans = [self.span(column) for column in self.all(within, "List")]
            elements = [e for e in elements if any(l <= e["absolutePosition"]["x"] < r for l, r in spans)]
        return elements

    @staticmethod
    def span(element):
        left = element["absolutePosition"]["x"]
        return left, left + element["size"]["width"]

    def shows(self, label, role=None, within=None):
        self.wait(lambda: self.all(label, role, within))

    def hides(self, label, role=None, within=None):
        self.wait(lambda: not self.all(label, role, within))

    def click(self, label, role="Button"):
        element = self.wait(lambda: self.all(label, role)[0])
        self.tool("click_element", elementHandle=element["handle"])

    def drag(self, label, x, y):
        element = self.wait(lambda: self.all(label, "Button")[0])
        self.tool("drag_element", elementHandle=element["handle"], target={"x": x, "y": y})

    def key(self, text, kind="PressAndRelease"):
        self.tool("dispatch_key_event", windowHandle=self.handle, text=text, eventType=kind)

    def shortcut(self, key):
        self.key(self.CONTROL, "Press")
        self.key(key)
        self.key(self.CONTROL, "Release")

    def type(self, label, text):
        """Clicks into a field and types."""
        self.click(label, "TextInput")
        for character in text:
            self.key(character)

    def screenshot(self, path):
        pathlib.Path(path).write_bytes(self.tool("take_screenshot", windowHandle=self.handle))


def cpu_seconds(process):
    """Processor time used by a running process so far."""
    created, ended, kernel, user = (wintypes.FILETIME() for _ in range(4))
    query = ctypes.windll.kernel32.GetProcessTimes
    query.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(wintypes.FILETIME)] * 4
    assert query(int(process._handle), created, ended, kernel, user), ctypes.WinError()
    return sum((t.dwHighDateTime << 32) + t.dwLowDateTime for t in (kernel, user)) / 1e7
