#!/usr/bin/env python3
"""Record app-cases from the Java program (the oracle).

    python3 rust/tools/record.py            # (re)record every rust/app-cases/*.in
    python3 rust/tools/record.py NAME ...   # only these cases

For each case `NAME.in` this pipes the file into the Java program and writes,
next to it:

    NAME.out    everything the Java program printed on stdout
    NAME.exit   line 1: exit code; line 2: first stderr line (may be empty)
    NAME.today  the date the recording ran on (yyyy-MM-dd); the Rust replay
                sets UMS_TODAY to it so LocalDate.now() agrees

Needs javac and java (JDK 21).
"""

import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = ROOT / "rust" / "app-cases"
JAVA_SRC = ROOT / "src"
CASE_TIMEOUT = 60


def compile_java(build: str) -> None:
    sources = sorted(str(p) for p in JAVA_SRC.rglob("*.java"))
    subprocess.run(
        ["javac", "-encoding", "UTF-8", "-nowarn", "-d", build, *sources],
        check=True,
    )


def record(name: str, build: str) -> str:
    result = subprocess.run(
        [
            "java",
            "-Dstdout.encoding=UTF-8",
            "-Duser.language=en",
            "-Duser.country=US",
            "-Dstderr.encoding=UTF-8",
            "-cp",
            build,
            "tester.Tester",
        ],
        input=(CASES / f"{name}.in").read_bytes(),
        capture_output=True,
        cwd=build,
        timeout=CASE_TIMEOUT,
    )
    errors = result.stderr.decode("utf-8", errors="replace").splitlines()
    first = next((line for line in errors if not line.startswith("Picked up ")), "")
    (CASES / f"{name}.out").write_bytes(result.stdout)
    (CASES / f"{name}.exit").write_text(f"{result.returncode}\n{first}\n", encoding="utf-8")
    (CASES / f"{name}.today").write_text(f"{date.today().isoformat()}\n", encoding="utf-8")
    return f"recorded {name}: exit {result.returncode} {first}".rstrip()


def main(argv: list[str]) -> None:
    names = argv or sorted(p.stem for p in CASES.glob("*.in"))
    with tempfile.TemporaryDirectory(prefix="ums-java-") as build:
        compile_java(build)
        with ThreadPoolExecutor(max_workers=os.cpu_count()) as pool:
            for line in pool.map(lambda name: record(name, build), names):
                print(line)


if __name__ == "__main__":
    main(sys.argv[1:])
