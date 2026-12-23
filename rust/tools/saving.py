#!/usr/bin/env python3
"""Compare what two builds of the program do with their data file.

    python3 rust/tools/saving.py A B [--jobs N] [--only NAME]

A and B are each a binary or a quoted command line, as in damaged_files.py. One
of them can be the Java program.

A recorded case is one session on one file. Here are the other cases: two sessions
at once, a file that is changed, moved or taken away while the program runs, links,
and permissions. Each build plays each scenario in a folder of its own. What they
print, their exit status, the first line of stderr and all that is in the folder
must be the same: names, bytes, permissions and where links lead. A scenario also
says what the program has to print, so that it does test what it is about.

Needs links and permissions, so Linux or macOS. Root may write to any file, so on
Linux the programs run without that right.
"""

import argparse
import ctypes
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Callable

DATA = "ums-data.txt"
SECOND = DATA + ".tmp"
TODAY = "2026-12-23"
TIMEOUT = 60
MENU = b"Enter your option: "

# What is typed, one word on a line. Three menus lead to the registration, and 5 opens or closes it.
IN = "1 1 1"
SWITCH = "5 Y"
OUT = "6 4 4 5"
CHANGE = f"{IN} {SWITCH} {OUT}"
ADD = f"{IN} 1 ANN a@b.c RDS F 3 Y Y {OUT}"
OPEN_AND_ADD = f"{IN} {SWITCH} 1 ANN a@b.c RDS F 3 Y Y {OUT}"

LOADED = f"Loaded the data in {DATA}."
SAVED = f"Your changes are saved in {DATA}."
NOT_SAVED = "Your changes are not saved."
FAILED = f"Could not save to {DATA}."
UNREADABLE = f"{DATA} could not be read. Move it away to start with the sample data."
CHANGED = f"{DATA} was changed by another session. It stays as it is, and your changes are not saved."


def lines(words: str) -> bytes:
    return "".join(word + "\n" for word in words.split()).encode()


class Session:
    """A running program. It waits whenever it has shown a menu."""

    def __init__(self, command: list[str], folder: Path, data: str | None):
        left_out = ("UMS_DATA", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")
        env = {name: value for name, value in os.environ.items() if name not in left_out}
        env["UMS_TODAY"] = TODAY
        if data is not None:
            env["UMS_DATA"] = data
        pipe = subprocess.PIPE
        self.process = subprocess.Popen(
            command, stdin=pipe, stdout=pipe, stderr=pipe, cwd=folder, env=env
        )
        self.timer = threading.Timer(TIMEOUT, self.process.kill)
        self.timer.start()
        self.out = b""

    def send(self, words: str) -> None:
        try:
            self.process.stdin.write(lines(words))
            self.process.stdin.flush()
        except BrokenPipeError:
            pass  # It has ended. What it printed shows why.

    def type(self, words: str, menus: int = 1) -> None:
        """Types something and waits until that many more menus are there."""
        menus += self.out.count(MENU)
        self.send(words)
        while self.out.count(MENU) < menus:
            some = os.read(self.process.stdout.fileno(), 1 << 16)
            if not some:
                break
            self.out += some


class World:
    """The folder of one build in one scenario, and all that was to be seen there."""

    def __init__(self, command: list[str], folder: Path):
        self.command = command
        self.folder = folder
        self.seen: dict[str, object] = {}
        self.ended = 0

    def start(self, data: str | None = None) -> Session:
        """A session that has shown the top menu."""
        session = Session(self.command, self.folder, data)
        session.type("")
        return session

    def end(self, session: Session, words: str) -> str:
        """Types the rest, and gives all that the session printed."""
        session.send(words)
        out, err = session.process.communicate()
        session.timer.cancel()
        self.ended += 1
        name = f"session {self.ended}"
        self.seen[f"stdout of {name}"] = session.out + out
        self.seen[f"exit status of {name}"] = session.process.returncode
        self.seen[f"stderr of {name}"] = err.split(b"\n")[0]
        return (session.out + out).decode(errors="replace")

    def play(self, words: str = CHANGE, data: str | None = None) -> str:
        """A whole session."""
        return self.end(Session(self.command, self.folder, data), words)

    def path(self, name: str = DATA) -> Path:
        return self.folder / name

    def move_behind_a_link(self) -> None:
        self.path("real").mkdir()
        self.path().rename(self.path("real/file"))
        self.path().symlink_to("real/file")

    def look(self) -> None:
        for path in sorted(self.folder.rglob("*")):
            name = path.relative_to(self.folder).as_posix()
            if path.is_symlink():
                self.seen[f"link {name}"] = os.readlink(path)
                continue
            self.seen[f"permissions of {name}"] = oct(path.stat().st_mode & 0o7777)
            self.seen[f"content of {name}"] = "a folder" if path.is_dir() else path.read_bytes()


# ---------------------------------------------------------------- the scenarios
#
# Each gives what its last session printed, and the messages that must be in it, each once.

Scenario = Callable[[World], tuple[str, list[str]]]


def two_sessions_without_a_file(w: World):
    a = w.start()
    w.play(ADD)
    return w.end(a, CHANGE), [CHANGED, NOT_SAVED]


def two_sessions_on_one_file(w: World):
    w.play()
    a = w.start()
    w.play(OPEN_AND_ADD)
    return w.end(a, f"{IN} {SWITCH} {SWITCH} {SWITCH} {OUT}"), [LOADED, CHANGED, NOT_SAVED]


def conflict_and_the_change_undone(w: World):
    w.play()
    a = w.start()
    w.play(OPEN_AND_ADD)
    return w.end(a, f"{IN} {SWITCH} {SWITCH} {OUT}"), [CHANGED]


def conflict_after_saving(w: World):
    a = w.start()
    a.type(IN, 3)
    a.type(SWITCH)
    w.play(OPEN_AND_ADD)
    return w.end(a, f"{SWITCH} {OUT}"), [CHANGED, NOT_SAVED]


def same_change_in_both(w: World):
    a = w.start()
    w.play()
    return w.end(a, CHANGE), [SAVED]


def same_change_in_both_and_then_another(w: World):
    a = w.start()
    w.play()
    return w.end(a, f"{IN} {SWITCH} {SWITCH} {OUT}"), [SAVED]


def put_back(w: World):
    w.play()
    first = w.path().read_bytes()
    a = w.start()
    a.type(IN, 3)
    w.path().write_bytes(b"something else")
    a.type(SWITCH)
    w.path().write_bytes(first)
    return w.end(a, OUT), [CHANGED, SAVED]


def one_byte_more(w: World):
    w.play()
    a = w.start()
    w.path().write_bytes(w.path().read_bytes() + b"\n")
    return w.end(a, CHANGE), [CHANGED, NOT_SAVED]


def emptied(w: World):
    w.play()
    a = w.start()
    w.path().write_bytes(b"")
    return w.end(a, CHANGE), [CHANGED, NOT_SAVED]


def taken_away(w: World):
    w.play()
    a = w.start()
    w.path().unlink()
    return w.end(a, CHANGE), [SAVED]


def taken_away_after_a_conflict(w: World):
    a = w.start()
    a.type(IN, 3)
    w.path().write_bytes(b"something else")
    a.type(SWITCH)
    w.path().unlink()
    return w.end(a, OUT), [CHANGED, SAVED]


def unreadable_and_then_changed(w: World):
    w.play()
    a = w.start()
    a.type(IN, 3)
    w.path().rename(w.path("kept"))
    w.path().mkdir()
    a.type(SWITCH)
    w.path().rmdir()
    w.path().write_bytes(b"something else")
    return w.end(a, OUT), [FAILED, CHANGED, NOT_SAVED]


def may_not_be_read_any_more(w: World):
    w.play()
    a = w.start()
    w.path().chmod(0)
    out = w.end(a, CHANGE)
    w.path().chmod(0o600)
    return out, [FAILED, NOT_SAVED]


def failure_and_the_change_undone(w: World):
    data = "missing/data.txt"
    return w.play(f"{IN} {SWITCH} {SWITCH} {OUT}", data), [f"Could not save to {data}."]


def failure_undone_after_saving(w: World):
    a = w.start()
    a.type(IN, 3)
    a.type(SWITCH)
    w.path().rename(w.path("kept"))
    w.path().mkdir()
    return w.end(a, f"{SWITCH} {SWITCH} {OUT}"), [FAILED, SAVED]


def folder_moved(w: World):
    w.path("folder").mkdir()
    data = "folder/data.txt"
    w.play(CHANGE, data)
    a = w.start(data)
    w.path("folder").rename(w.path("moved"))
    return w.end(a, CHANGE), [f"Could not save to {data}.", NOT_SAVED]


def link(w: World):
    w.play()
    w.move_behind_a_link()
    return w.play(), [LOADED, SAVED]


def link_to_a_link(w: World):
    w.play()
    w.move_behind_a_link()
    w.path("real/file").rename(w.path("real/last"))
    w.path("real/file").symlink_to("last")
    return w.play(), [LOADED, SAVED]


def link_to_a_folder(w: World):
    w.path("real").mkdir()
    w.path("link").symlink_to("real")
    data = "link/data.txt"
    w.play(CHANGE, data)
    return w.play(CHANGE, data), [f"Your changes are saved in {data}."]


def link_to_nothing(w: World):
    w.path().symlink_to("nothing")
    return w.play(), [SAVED]


def link_to_itself(w: World):
    w.path().symlink_to(DATA)
    return w.play(), [UNREADABLE]


def link_made_meanwhile(w: World):
    w.play()
    a = w.start()
    w.move_behind_a_link()
    return w.end(a, CHANGE), [SAVED]


def link_and_a_strange_second_file(w: World):
    w.play()
    w.move_behind_a_link()
    w.path(SECOND).write_bytes(b"mine")
    return w.play(), [LOADED, SAVED]


def permissions(mode: int) -> Scenario:
    def scenario(w: World):
        w.play()
        w.path().chmod(mode)
        return w.play(), [LOADED, SAVED]

    scenario.__name__ = f"permissions_{mode:o}"
    return scenario


def write_protected(w: World):
    w.play()
    w.path().chmod(0o444)
    return w.play(), [LOADED, FAILED, NOT_SAVED]


def write_protected_for_a_while(w: World):
    w.play()
    w.path().chmod(0o400)
    a = w.start()
    a.type(IN, 3)
    a.type(SWITCH)
    w.path().chmod(0o600)
    return w.end(a, OUT), [FAILED, SAVED]


def write_protected_behind_a_link(w: World):
    w.play()
    w.move_behind_a_link()
    w.path("real/file").chmod(0o444)
    return w.play(), [FAILED, NOT_SAVED]


def write_protected_folder(w: World):
    w.path("folder").mkdir()
    data = "folder/data.txt"
    w.play(CHANGE, data)
    w.path("folder").chmod(0o555)
    out = w.play(CHANGE, data)
    w.path("folder").chmod(0o755)
    return out, [f"Could not save to {data}.", NOT_SAVED]


def second_file_left_over(w: World):
    w.play()
    w.path().chmod(0o600)
    w.path(SECOND).write_bytes(b"half a file" * 10000)
    return w.play(), [SAVED]


def second_file_in_a_conflict(w: World):
    a = w.start()
    w.play(ADD)
    w.path(SECOND).write_bytes(b"mine")
    return w.end(a, CHANGE), [CHANGED, NOT_SAVED]


def second_file_and_write_protected(w: World):
    w.play()
    w.path().chmod(0o444)
    w.path(SECOND).write_bytes(b"mine")
    return w.play(), [FAILED, NOT_SAVED]


def second_file_is_a_folder(w: World):
    w.path(SECOND).mkdir()
    return w.play(), [FAILED, NOT_SAVED]


def long_way_to_the_file(w: World):
    w.path("Uni data é").mkdir()
    data = f"{w.folder}/Uni data é/../Uni data é/./data.txt"
    w.play(CHANGE, data)
    w.path("Uni data é/data.txt").chmod(0o640)
    return w.play(CHANGE, data), [f"Your changes are saved in {data}."]


SCENARIOS: list[Scenario] = [
    two_sessions_without_a_file,
    two_sessions_on_one_file,
    conflict_and_the_change_undone,
    conflict_after_saving,
    same_change_in_both,
    same_change_in_both_and_then_another,
    put_back,
    one_byte_more,
    emptied,
    taken_away,
    taken_away_after_a_conflict,
    unreadable_and_then_changed,
    may_not_be_read_any_more,
    failure_and_the_change_undone,
    failure_undone_after_saving,
    folder_moved,
    link,
    link_to_a_link,
    link_to_a_folder,
    link_to_nothing,
    link_to_itself,
    link_made_meanwhile,
    link_and_a_strange_second_file,
    *map(permissions, (0o600, 0o640, 0o666, 0o755)),
    write_protected,
    write_protected_for_a_while,
    write_protected_behind_a_link,
    write_protected_folder,
    second_file_left_over,
    second_file_in_a_conflict,
    second_file_and_write_protected,
    second_file_is_a_folder,
    long_way_to_the_file,
]


# ---------------------------------------------------------------- play and compare


def play(command: list[str], scenario: Scenario) -> tuple[dict[str, object], list[str]]:
    """All that was to be seen, and the messages that were not there once."""
    with tempfile.TemporaryDirectory(prefix="ums-saving-") as directory:
        folder = Path(directory).resolve()
        world = World(command, folder)
        out, messages = scenario(world)
        world.look()
    # The two builds run in different folders, and a message may name its own.
    seen = {
        name: value.replace(bytes(folder), b"FOLDER") if isinstance(value, bytes) else value
        for name, value in world.seen.items()
    }
    return seen, [text for text in messages if out.count(f"Message: {text}") != 1]


def difference(a: dict[str, object], b: dict[str, object]) -> str | None:
    for name in [*a, *(name for name in b if name not in a)]:
        x, y = a.get(name, "is not there"), b.get(name, "is not there")
        if x == y:
            continue
        if isinstance(x, bytes) and isinstance(y, bytes):
            xs, ys = x.split(b"\n"), y.split(b"\n")
            i = next((i for i, (p, q) in enumerate(zip(xs, ys)) if p != q), min(len(xs), len(ys)))
            name = f"{name}, line {i + 1}"
            x, y = (part[i] if i < len(part) else "is not there" for part in (xs, ys))
        return f"{name} differs:\n  A {str(x)[:300]}\n  B {str(y)[:300]}"
    return None


def command(text: str) -> list[str]:
    words = shlex.split(text)
    found = shutil.which(words[0])
    if found is None:
        sys.exit(f"cannot run {words[0]}")
    return [os.path.abspath(found), *words[1:]]


def without_the_rights_of_root() -> None:
    """Permissions count for the programs that this thread and its threads start from now on."""
    if sys.platform == "linux" and os.geteuid() == 0:
        drop_from_bounding_set = 24
        for capability in (1, 2):  # CAP_DAC_OVERRIDE and CAP_DAC_READ_SEARCH
            ctypes.CDLL(None).prctl(drop_from_bounding_set, capability, 0, 0, 0)


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("a", metavar="A")
    parser.add_argument("b", metavar="B")
    parser.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    parser.add_argument("--only", metavar="NAME", help="play this scenario alone")
    args = parser.parse_args()
    if os.name != "posix":
        sys.exit("needs Linux or macOS")
    builds = {"A": command(args.a), "B": command(args.b)}
    scenarios = [s for s in SCENARIOS if args.only in (None, s.__name__)]
    if not scenarios:
        sys.exit("NAME is one of: " + " ".join(s.__name__ for s in SCENARIOS))
    without_the_rights_of_root()

    def compare(scenario: Scenario) -> list[str]:
        problems, seen = [], []
        for name, build in builds.items():
            result, missing = play(build, scenario)
            seen.append(result)
            problems += [f"{name} does not say this once: {text}" for text in missing]
        different = difference(*seen)
        return problems + ([different] if different else [])

    failures = 0
    with ThreadPoolExecutor(args.jobs) as pool:
        for scenario, problems in zip(scenarios, pool.map(compare, scenarios)):
            failures += bool(problems)
            for problem in problems:
                print(f"{scenario.__name__}: {problem}")
    print(f"{len(scenarios)} scenarios, {failures} of them wrong")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
