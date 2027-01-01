"""Shared pieces of the E2E suite: case registry, isolated boards, MCP and window drivers, memory."""

import base64
import concurrent.futures
import copy
import ctypes
import http.client
import json
import os
import pathlib
import random
import socket
import struct
import subprocess
import tempfile
import threading
import time
import zlib
from ctypes import wintypes

REPO = pathlib.Path(__file__).resolve().parents[2]
BIN = pathlib.Path(os.environ.get("SHIVE_BIN", REPO / "target" / "release")).resolve()
GUI = pathlib.Path(os.environ.get("SHIVE_GUI", REPO / "target" / "debug" / "shive.exe"))
CASES = {}
PROJECT_SETTINGS = "This project's settings"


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
        self._others = []

    def another(self):
        """Another computer: a board and folders of its own."""
        self._others.append(Env())
        return self._others[-1]

    def folder(self, name, git=True):
        folder = self.path / name
        (folder / ".git" if git else folder).mkdir(parents=True)
        return folder

    def variables(self, **extra):
        return {**os.environ, "SHIVE_HOME": str(self.home), "SHIVE_LANG": "en", **extra}

    def spawn(self, command, **options):
        child = subprocess.Popen(command, **options)
        self._children.append(child)
        return child

    def agent(self, cwd, modern=True):
        return Agent(self, cwd, modern)

    def window(self, visible=False, windows_language="en", program=GUI, **variables):
        return Window(self, visible, program, SHIVE_LANG=windows_language, **variables)

    def close(self):
        for other in self._others:
            other.close()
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
        """Calls a tool that must fail and returns the explanation. `Window.wait` asks again until it does."""
        try:
            text = self.call(tool, **arguments)
        except ToolError as error:
            return str(error)
        raise ToolError(f"{tool} should have been refused, got: {text}")


def window_of(process):
    """Handle of the top-level window of a process."""
    user32, found = ctypes.windll.user32, []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(window, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        # Windows without a title belong to the window library, not to the owner.
        if owner.value == process.pid and user32.IsWindowVisible(window) and user32.GetWindowTextLengthW(window):
            found.append(window)
        return True

    user32.EnumWindows(visit, 0)
    assert found, "the process has no visible window"
    return found[0]


def close_window(process):
    """Closes the window of a process the way Windows does, for example on Alt+F4."""
    ctypes.windll.user32.PostMessageW(window_of(process), 0x0010, 0, 0)  # WM_CLOSE


class Frame:
    """The window of a process as Windows sees it. Works with messages, never with the real mouse."""

    def __init__(self, process):
        self.user32, self.window = ctypes.windll.user32, window_of(process)
        self.user32.SetProcessDPIAware()

    def _area(self, query, *arguments):
        area = wintypes.RECT()
        assert query(*arguments, ctypes.byref(area)), ctypes.WinError()
        return area.left, area.top, area.right, area.bottom

    def outer(self):
        return self._area(self.user32.GetWindowRect, self.window)

    def inner(self):
        return self._area(self.user32.GetClientRect, self.window)

    def work_area(self):
        area = wintypes.RECT()
        assert self.user32.SystemParametersInfoW(0x0030, 0, ctypes.byref(area), 0)  # SPI_GETWORKAREA
        return area.left, area.top, area.right, area.bottom

    def least(self):
        """The smallest size that the window allows Windows to give it."""
        limits = (wintypes.LONG * 10)()  # MINMAXINFO
        self._ask(0x0024, 0, limits)  # WM_GETMINMAXINFO
        return limits[6], limits[7]

    def come_to_monitor(self, percent):
        """Tells the window that it is on a monitor with this scale now, as Windows does."""
        dpi = 96 * percent // 100
        self._ask(0x02E0, dpi << 16 | dpi, wintypes.RECT(*self.outer()))  # WM_DPICHANGED

    def _ask(self, message, number, content):
        self.user32.SendMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, ctypes.c_void_p]
        self.user32.SendMessageW(self.window, message, number, ctypes.byref(content))

    def style(self):
        return self.user32.GetWindowLongW(self.window, -16)  # GWL_STYLE

    def maximize(self):
        self.user32.PostMessageW(self.window, 0x0112, 0xF030, 0)  # WM_SYSCOMMAND, SC_MAXIMIZE

    def minimized(self):
        return bool(self.user32.IsIconic(self.window))

    def restore(self):
        self.user32.PostMessageW(self.window, 0x0112, 0xF120, 0)  # WM_SYSCOMMAND, SC_RESTORE

    def click(self, x, y):
        # All at once: the real pointer is elsewhere, and Windows soon tells the app that it left.
        for message, button in [(0x0200, 0), (0x0201, 1), (0x0202, 0)]:  # Move, press, release.
            self.user32.PostMessageW(self.window, message, button, y << 16 | x)

    def control(self, letter, capital=False):
        """Presses Ctrl and a letter in the window alone, optionally with Caps Lock on."""
        thread = self.user32.GetWindowThreadProcessId(self.window, None)
        mine = ctypes.windll.kernel32.GetCurrentThreadId()
        # Messages do not change what Windows tells the app about keys being held, so that is set too.
        assert self.user32.AttachThreadInput(mine, thread, True), "no access to the keys of the window"
        before, held = (ctypes.c_ubyte * 256)(), (ctypes.c_ubyte * 256)()
        self.user32.GetKeyboardState(before)
        held[0x11] = held[0xA2] = 0x80  # VK_CONTROL, VK_LCONTROL
        held[0x14] = int(capital)  # VK_CAPITAL
        try:
            self.user32.SetKeyboardState(held)
            for key, up in ((0x11, False), (ord(letter), False), (ord(letter), True), (0x11, True)):
                scan = self.user32.MapVirtualKeyW(key, 0)
                flags = 0xC0000001 if up else 1
                self.user32.PostMessageW(self.window, 0x0101 if up else 0x0100, key, ctypes.c_long(flags | scan << 16))
            time.sleep(0.3)
        finally:
            self.user32.SetKeyboardState(before)
            self.user32.AttachThreadInput(mine, thread, False)

    def press(self, x, heights):
        """Drags something inside of the window up or down along these heights."""
        steps = [(0x0200, 0, heights[0]), (0x0201, 1, heights[0]), *[(0x0200, 1, y) for y in heights], (0x0202, 0, heights[-1])]
        for message, button, y in steps:
            self.user32.PostMessageW(self.window, message, button, y << 16 | x)
            time.sleep(0.03)

    def drag(self, x, y):
        """Drags a point of the window and tells whether the app left the move to Windows.

        It then lets go of the mouse before the button is up. Windows itself only follows a
        button that is really pressed, so the window stays where it is.
        """
        released = []
        report = ctypes.WINFUNCTYPE(None, *[wintypes.HANDLE] * 3, *[wintypes.LONG] * 2, *[wintypes.DWORD] * 2)(
            lambda *event: released.append(event)
        )
        owner = wintypes.DWORD()
        self.user32.GetWindowThreadProcessId(self.window, ctypes.byref(owner))
        self.user32.SetWinEventHook.restype = wintypes.HANDLE
        # EVENT_SYSTEM_CAPTUREEND
        hook = self.user32.SetWinEventHook(0x0009, 0x0009, None, report, owner.value, 0, 0)
        assert hook, "no events from Windows"
        # The app only knows the pointer from its moves, so one comes before the press.
        moves = [(0x0200, 1, x + 5 * step) for step in range(1, 12)]
        for message, button, left in [(0x0200, 0, x), (0x0201, 1, x), *moves]:
            self.user32.PostMessageW(self.window, message, button, y << 16 | left)
            time.sleep(0.03)
            self.user32.PeekMessageW(ctypes.byref(wintypes.MSG()), None, 0, 0, 1)
        self.user32.UnhookWinEvent(wintypes.HANDLE(hook))
        self.user32.PostMessageW(self.window, 0x001F, 0, 0)  # WM_CANCELMODE
        self.user32.PostMessageW(self.window, 0x0202, 0, y << 16 | x)  # WM_LBUTTONUP
        return bool(released)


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

    RETURN, ESCAPE, CONTROL, END = "\n", "\x1b", "\x11", "\uf72b"
    TAB, UP, DOWN, LEFT, RIGHT, MENU = "\t", "\uf700", "\uf701", "\uf702", "\uf703", "\uf735"

    def __init__(self, env, visible, program, **variables):
        self._port = free_port()
        self._connections = threading.local()
        extra = {"SLINT_MCP_PORT": str(self._port), **variables}
        if not visible:
            extra["SLINT_BACKEND"] = "headless-software"
        self.process = env.spawn([str(program)], env=env.variables(**extra), stderr=subprocess.DEVNULL)
        self.attach()

    def attach(self):
        """Takes hold of the window that answers now, also after the app has started itself again."""
        self.handle = self.wait(lambda: self.tool("list_windows")["windowHandles"][0])
        self.root = self.tool("get_window_properties", windowHandle=self.handle)["rootElementHandle"]
        self.wait(lambda: not self.all("Loading…"))

    def _connect(self):
        """Opens a connection to the test server that is known to work.

        On Windows the server now and then never notices what comes over a new connection, about
        once in ten thousand. One that has answered keeps answering, so each thread stays with its own,
        and a read goes first: unlike an action it can be repeated.
        """
        for attempt in range(5):
            server = http.client.HTTPConnection("127.0.0.1", self._port, timeout=1)
            try:
                self._ask(server, "list_windows", {})
                server.sock.settimeout(10)
                return server
            except OSError as error:
                server.close()
                if attempt == 4 or not isinstance(error, TimeoutError):
                    raise

    @staticmethod
    def _ask(server, name, arguments):
        body = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}
        server.request("POST", "/mcp", json.dumps(body), {"Content-Type": "application/json"})
        return json.loads(server.getresponse().read())["result"]

    def tool(self, name, **arguments):
        mine = self._connections
        if not getattr(mine, "server", None):
            mine.server = self._connect()
        try:
            result = self._ask(mine.server, name, arguments)
        except OSError:
            mine.server.close()
            mine.server = None
            raise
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

    def find(self, **criterion):
        """Handles of all elements that meet one criterion of the test server."""
        # The query starts with the descendants by itself. Asking for them once more would leave
        # out the outermost elements of the window and of every menu and dialog.
        found = self.tool("query_element_descendants", elementHandle=self.root, queryStack=[criterion], findAll=True)
        handles = found.get("elementHandles", [])
        return list({tuple(sorted(h.items())): h for h in handles}.values())

    def all(self, label, role=None, within=None):
        """Properties of all elements with this accessible name, inside a column if given."""
        handles = self.find(matchElementAccessibleLabel=label)
        elements = [{**self.tool("get_element_properties", elementHandle=h), "handle": h} for h in handles]
        elements = [e for e in elements if role in (None, e.get("accessibleRole"))]
        if within:
            spans = [self.span(column) for column in self.all(within, "List")]
            elements = [e for e in elements if any(l <= e["absolutePosition"]["x"] < r for l, r in spans)]
        return elements

    def inside(self, dialog):
        """The same window, but only what is in an open dialog."""
        view = copy.copy(self)
        view.root = self.wait(lambda: self.all(dialog, "Groupbox")[0])["handle"]
        return view

    @staticmethod
    def span(element):
        left = element["absolutePosition"]["x"]
        return left, left + element["size"]["width"]

    def shows(self, label, role=None, within=None):
        self.wait(lambda: self.all(label, role, within))

    def hides(self, label, role=None, within=None):
        self.wait(lambda: not self.all(label, role, within))

    def click(self, label, role="Button", **how):
        """Clicks an element, with `button="Right"` for its menu."""
        element = self.wait(lambda: self.usable(label, role)[0])
        self.tool("click_element", elementHandle=element["handle"], **how)

    def usable(self, label, role="Button"):
        """Only what a click has an effect on."""
        return [e for e in self.all(label, role) if e.get("accessibleEnabled", role != "Button")]

    def hover(self, label, role="Button"):
        element = self.wait(lambda: self.all(label, role)[0])
        self.tool("hover_element", elementHandle=element["handle"])

    def dark(self):
        """Whether the window is drawn dark, told by the first pixel, which is the edge line."""
        # The first byte is the filter of the row, which leaves its first pixel as it is.
        return max(self._picture()[0][1:4]) < 128

    def ink(self, element, width, picture):
        """How much the left part of an element differs from its corner, and where that ends.

        `picture` comes from `pixels`, which takes seconds, so one serves many elements.
        """
        rows, step = picture
        x, y = (round(element["absolutePosition"][axis]) for axis in "xy")
        back = rows[y][x * step : x * step + 3]
        ink, right = 0, 0
        for row in rows[y : y + round(element["size"]["height"])]:
            for column in range(width):
                at = (x + column) * step
                difference = sum(abs(a - b) for a, b in zip(row[at : at + 3], back))
                ink += difference
                if difference > 60:
                    right = max(right, column)
        return ink, right

    def _picture(self):
        """The content of a screenshot, still filtered as PNG does it, its width and the bytes of one pixel."""
        image, data, at = self.tool("take_screenshot", windowHandle=self.handle), b"", 8
        width, _, _, colours = struct.unpack(">IIBB", image[16:26])
        while at < len(image):
            size = int.from_bytes(image[at : at + 4], "big")
            if image[at + 4 : at + 8] == b"IDAT":
                data += image[at + 8 : at + 8 + size]
            at += size + 12
        return zlib.decompress(data), width, {2: 3, 6: 4}[colours]

    def pixels(self):
        """The rows of a picture of the window, and the bytes of one pixel."""
        data, width, step = self._picture()
        line, rows = width * step, []
        above = bytes(line)
        for start in range(0, len(data), line + 1):
            kind, row = data[start], bytearray(data[start + 1 : start + 1 + line])
            for i in range(line if kind else 0):
                left, up = row[i - step] if i >= step else 0, above[i]
                corner = above[i - step] if i >= step else 0
                near = left + up - corner
                paeth = min((left, up, corner), key=lambda value: abs(near - value))
                row[i] = (row[i] + (0, left, up, (left + up) // 2, paeth)[kind]) & 255
            rows.append(row)
            above = row
        return rows, step

    def scale(self):
        """How many pixels of the screen one of the interface takes, and the size in those of the screen."""
        window = self.tool("get_window_properties", windowHandle=self.handle)
        return round(window["scaleFactor"], 2), (window["size"]["width"], window["size"]["height"])

    def grip(self):
        """The empty part of the top bar. It has no name, because it is not a control."""
        return self.find(matchElementId="TopBar::grip")[0]

    def drag(self, label, x, y):
        element = self.wait(lambda: self.all(label, "Button")[0])
        self.tool("drag_element", elementHandle=element["handle"], target={"x": x, "y": y})

    def held(self):
        """The card in the hand while it is dragged or glides into its place."""
        return self.find(matchElementId="DragLayer::held")

    def dragging(self, label, x, y):
        """Drags like `drag` and yields again and again until the card is dropped."""
        with concurrent.futures.ThreadPoolExecutor(1) as pool:
            drag = pool.submit(self.drag, label, x, y)
            while not drag.done():
                yield
            drag.result()

    def top(self, label):
        """Upper edge of a card, or None while it is not on the screen."""
        try:
            cards = self.all(label, "Button")
        except ToolError:
            return None  # A drop replaced the card between the two questions.
        return cards[0]["absolutePosition"]["y"] if cards else None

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

    def write_task(self, title):
        """Adds a task with the keyboard alone."""
        self.shortcut("n")
        self.wait(lambda: self.all("Title", "TextInput")[0].get("accessibleValue", "") == "")
        for character in title + self.RETURN:
            self.key(character)
        self.shows(title, "Button")

    def project_settings(self, project):
        """Opens the settings of the open project and returns the view of them."""
        self.click(f"Project: {project}")
        self.click(PROJECT_SETTINGS)
        return self.inside(PROJECT_SETTINGS)

    def column_menu(self, column, row):
        """Chooses something for all cards of a column."""
        self.click(f"Column menu: {column}")
        self.click(row)

    def screenshot(self, path):
        pathlib.Path(path).write_bytes(self.tool("take_screenshot", windowHandle=self.handle))


def cpu_seconds(process):
    """Processor time used by a running process so far."""
    created, ended, kernel, user = (wintypes.FILETIME() for _ in range(4))
    query = ctypes.windll.kernel32.GetProcessTimes
    query.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(wintypes.FILETIME)] * 4
    assert query(int(process._handle), created, ended, kernel, user), ctypes.WinError()
    return sum((t.dwHighDateTime << 32) + t.dwLowDateTime for t in (kernel, user)) / 1e7


def folder_dialogs(process):
    """Handles of the visible dialogs of Windows that belong to a process."""
    user32, found = ctypes.windll.user32, []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(window, _):
        owner, name = wintypes.DWORD(), ctypes.create_unicode_buffer(16)
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        user32.GetClassNameW(window, name, 16)
        if owner.value == process.pid and name.value == "#32770" and user32.IsWindowVisible(window):
            found.append(window)
        return True

    user32.EnumWindows(visit, 0)
    return found
