#!/usr/bin/env python3
"""Record app-cases from the Java program (the oracle).

    python3 rust/tools/record.py            # (re)record every rust/app-cases/*.in
    python3 rust/tools/record.py NAME ...   # only these cases
    python3 rust/tools/record.py --to DIR [NAME ...]
                                            # write the recordings to DIR instead

A case is made by hand of:

    NAME.in     what is typed
    NAME.today  the date the program runs on (yyyy-MM-dd, given as UMS_TODAY);
                2026-12-23 is written if there is none
    NAME.data   optional: the data file (ums-data.txt) the session starts with

Each session runs in an empty directory of its own. This writes, next to the
input:

    NAME.out    everything the Java program printed on stdout
    NAME.exit   line 1: exit code; line 2: first stderr line (may be empty)
    NAME.saved  the data file after the session; no file if there was none

Needs javac and java (JDK 21).
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = ROOT / "rust" / "app-cases"
JAVA_SRC = ROOT / "src"
DATA_FILE = "ums-data.txt"
DEFAULT_TODAY = "2026-12-23"
CASE_TIMEOUT = 60


def compile_java(build: str) -> None:
    sources = sorted(str(p) for p in JAVA_SRC.rglob("*.java"))
    subprocess.run(
        ["javac", "-encoding", "UTF-8", "-nowarn", "-d", build, *sources],
        check=True,
    )


def record(name: str, build: str, target: Path) -> str:
    case = CASES / name
    today_file = case.with_suffix(".today")
    today = today_file.read_text().strip() if today_file.exists() else DEFAULT_TODAY
    env = {k: v for k, v in os.environ.items() if k != "UMS_DATA"}
    env["UMS_TODAY"] = today
    with tempfile.TemporaryDirectory(prefix="ums-case-") as directory:
        data = Path(directory) / DATA_FILE
        if case.with_suffix(".data").exists():
            shutil.copyfile(case.with_suffix(".data"), data)
        result = subprocess.run(
            [
                "java",
                # Or Java may warn on stdout that another Java holds the file for it.
                "-XX:-UsePerfData",
                "-Dstdout.encoding=UTF-8",
                "-Duser.language=en",
                "-Duser.country=US",
                "-Dstderr.encoding=UTF-8",
                "-cp",
                build,
                "tester.Tester",
            ],
            input=case.with_suffix(".in").read_bytes(),
            capture_output=True,
            cwd=directory,
            env=env,
            timeout=CASE_TIMEOUT,
        )
        saved = data.read_bytes() if data.exists() else None
        left = sorted(p.name for p in Path(directory).iterdir() if p != data)
    if left:
        raise RuntimeError(f"{name}: the session left {', '.join(left)} behind")
    errors = result.stderr.decode("utf-8", errors="replace").splitlines()
    first = next((line for line in errors if not line.startswith("Picked up ")), "")
    out = target / name
    out.with_suffix(".out").write_bytes(result.stdout)
    out.with_suffix(".exit").write_text(f"{result.returncode}\n{first}\n", encoding="utf-8")
    out.with_suffix(".today").write_text(f"{today}\n", encoding="utf-8")
    if saved is None:
        out.with_suffix(".saved").unlink(missing_ok=True)
    else:
        out.with_suffix(".saved").write_bytes(saved)
    return f"recorded {name}: exit {result.returncode} {first}".rstrip()


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--to", type=Path, default=CASES, metavar="DIR")
    parser.add_argument("names", nargs="*", metavar="NAME")
    args = parser.parse_args()
    if not args.to.is_dir():
        sys.exit(f"{args.to} is not a directory")
    names = args.names or sorted(p.stem for p in CASES.glob("*.in"))
    with tempfile.TemporaryDirectory(prefix="ums-java-") as build:
        compile_java(build)
        with ThreadPoolExecutor(max_workers=os.cpu_count()) as pool:
            for line in pool.map(lambda name: record(name, build, args.to), names):
                print(line)


if __name__ == "__main__":
    main()
