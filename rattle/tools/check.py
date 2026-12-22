#!/usr/bin/env python3
"""Replay the recorded Java cases against a build of the Rattle port.

    python3 rattle/tools/check.py BINARY            # every rust/app-cases/*.in
    python3 rattle/tools/check.py BINARY NAME ...   # only these cases

The cases are the Rust port's (`rust/app-cases`, recorded from the Java program
by `rust/tools/record.py`). Each compares all of stdout, the exit status and the
first line of stderr, with UMS_TODAY set to the day of the recording.
"""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

CASES = Path(__file__).resolve().parents[2] / "rust" / "app-cases"
CASE_TIMEOUT = 60


def first_difference(expected: bytes, actual: bytes) -> str:
    ours, theirs = actual.splitlines(), expected.splitlines()
    for number, (e, a) in enumerate(zip(theirs, ours), 1):
        if e != a:
            return f"stdout line {number}:\n  java:   {e!r}\n  rattle: {a!r}"
    return f"stdout has {len(ours)} lines, and Java's {len(theirs)}"


def check(binary: str, name: str) -> list[str]:
    case = CASES / name
    today = case.with_suffix(".today").read_text().strip()
    code, error = (case.with_suffix(".exit").read_text(encoding="utf-8") + "\n\n").split("\n")[:2]
    try:
        result = subprocess.run(
            [binary],
            input=case.with_suffix(".in").read_bytes(),
            capture_output=True,
            env={**os.environ, "UMS_TODAY": today},
            timeout=CASE_TIMEOUT,
        )
    except subprocess.TimeoutExpired:
        return [f"still running after {CASE_TIMEOUT} seconds"]
    problems = []
    expected = case.with_suffix(".out").read_bytes()
    if result.stdout != expected:
        problems.append(first_difference(expected, result.stdout))
    if str(result.returncode) != code:
        problems.append(f"exit status {result.returncode}, and Java's is {code}")
    actual_error = (result.stderr.decode("utf-8", errors="replace").splitlines() or [""])[0]
    if actual_error != error:
        problems.append(f"stderr {actual_error!r}, and Java's is {error!r}")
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
