#!/usr/bin/env python3
"""Replay the recorded Java cases against a build of the Rattle port.

    python3 rattle/tools/check.py BINARY            # every rust/app-cases/*.in
    python3 rattle/tools/check.py BINARY NAME ...   # only these cases

The cases are the Rust port's (`rust/app-cases`, recorded from the Java program
by `rust/tools/record.py`). Each runs in an empty directory of its own, with
UMS_TODAY set to its date and `NAME.data`, if there is one, in place as the data
file. This compares all of stdout, the exit status, the first line of stderr and
the data file left behind, which is `NAME.saved`, or none without one.
"""

import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from itertools import zip_longest
from pathlib import Path

CASES = Path(__file__).resolve().parents[2] / "rust" / "app-cases"
CASE_TIMEOUT = 60
DATA = "ums-data.txt"


def first_difference(what: str, expected: bytes, actual: bytes) -> list[str]:
    lines = zip_longest(expected.split(b"\n"), actual.split(b"\n"))
    for number, (e, a) in enumerate(lines, 1):
        if e != a:
            return [f"{what} line {number}:\n  java:   {e!r}\n  rattle: {a!r}"]
    return []


def check(binary: str, name: str) -> list[str]:
    def read(extension: str) -> bytes | None:
        path = CASES / f"{name}.{extension}"
        return path.read_bytes() if path.exists() else None

    typed, expected, code_and_error, today = (read(kind) for kind in ("in", "out", "exit", "today"))
    if typed is None or expected is None or code_and_error is None or today is None:
        return ["not recorded: it needs .in, .out, .exit and .today"]
    code, error = (code_and_error.decode() + "\n\n").split("\n")[:2]
    env = {**os.environ, "UMS_TODAY": today.decode().strip()}
    env.pop("UMS_DATA", None)
    with tempfile.TemporaryDirectory(prefix="ums-case-") as folder:
        data = read("data")
        if data is not None:
            Path(folder, DATA).write_bytes(data)
        try:
            result = subprocess.run(
                [binary], input=typed, capture_output=True, env=env, cwd=folder, timeout=CASE_TIMEOUT
            )
        except subprocess.TimeoutExpired:
            return [f"still running after {CASE_TIMEOUT} seconds"]
        files = {path.name: path.read_bytes() for path in Path(folder).iterdir()}
    problems = first_difference("stdout", expected, result.stdout)
    if str(result.returncode) != code:
        problems.append(f"exit status {result.returncode}, and Java's is {code}")
    actual_error = (result.stderr.decode("utf-8", errors="replace").splitlines() or [""])[0]
    if actual_error != error:
        problems.append(f"stderr {actual_error!r}, and Java's is {error!r}")
    saved, left = read("saved"), files.pop(DATA, None)
    if saved is not None and left is not None:
        problems += first_difference(DATA, saved, left)
    elif saved != left:
        problems.append(f"{DATA} is {'missing' if left is None else 'there, and the Java leaves none'}")
    if files:
        problems.append(f"it left {', '.join(sorted(files))} behind")
    return problems


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    binary = str(Path(sys.argv[1]).resolve())
    names = sys.argv[2:] or sorted(p.stem for p in CASES.glob("*.in"))
    if not names:
        print(f"no cases in {CASES}")
        return 2
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        results = list(pool.map(lambda name: check(binary, name), names))
    failed = 0
    for name, problems in zip(names, results):
        if problems:
            failed += 1
            print(f"--- {name}", *problems, sep="\n")
    print(f"{len(names) - failed} of {len(names)} cases match the Java program")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
