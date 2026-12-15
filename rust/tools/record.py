#!/usr/bin/env python3
"""Record app-cases from the original Java program (the oracle).

    python3 rust/tools/record.py            # (re)record every rust/app-cases/*.in
    python3 rust/tools/record.py NAME ...   # only these cases

For each case `NAME.in` this writes, next to it:

    NAME.out    everything the Java program printed on stdout
    NAME.exit   line 1: exit code; line 2: first stderr line (may be empty)
    NAME.today  the date the recording ran on (yyyy-MM-dd); the Rust replay
                sets UMS_TODAY to it so LocalDate.now() agrees

Why not just pipe the input in: the Java program opens many
`new Scanner(System.in)` objects and each one buffers whatever is in the
pipe, so piped input lands in the wrong scanner and is lost. Typed input
arrives one line per read(2). This script reproduces that: it writes the
next line only once the JVM sits blocked in read(0) on an empty pipe, and
closes stdin (EOF) when the program blocks with no lines left.

Linux only (it reads /proc/<pid>/task/*/syscall). Needs javac and java.
"""

import fcntl
import os
import platform
import struct
import subprocess
import sys
import termios
import time
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = ROOT / "rust" / "app-cases"
JAVA_SRC = ROOT / "src"
BUILD = Path(os.environ.get("UMS_JAVA_BUILD", "/tmp/ums-java-classes"))

READ_SYSCALL = {"x86_64": "0", "aarch64": "63"}[platform.machine()]
POLL = 0.002
SETTLE = 0.03  # blocked this long on an empty pipe => really waiting for input
CASE_TIMEOUT = 120


def compile_java() -> None:
    BUILD.mkdir(parents=True, exist_ok=True)
    sources = sorted(str(p) for p in JAVA_SRC.rglob("*.java"))
    subprocess.run(
        ["javac", "-encoding", "UTF-8", "-nowarn", "-d", str(BUILD), *sources],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def blocked_on_stdin(pid: int) -> bool:
    try:
        tasks = os.listdir(f"/proc/{pid}/task")
    except FileNotFoundError:
        return False
    for tid in tasks:
        try:
            with open(f"/proc/{pid}/task/{tid}/syscall") as f:
                fields = f.read().split()
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        if len(fields) >= 2 and fields[0] == READ_SYSCALL and fields[1] == "0x0":
            return True
    return False


def pending(fd: int) -> int:
    buf = fcntl.ioctl(fd, termios.FIONREAD, struct.pack("i", 0))
    return struct.unpack("i", buf)[0]


def wait_for_input_request(proc: subprocess.Popen, fd: int) -> bool:
    """True once the program waits for input; False if it exited."""
    since = None
    deadline = time.monotonic() + CASE_TIMEOUT
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            return False
        if pending(fd) == 0 and blocked_on_stdin(proc.pid):
            since = since or time.monotonic()
            if time.monotonic() - since >= SETTLE:
                return True
        else:
            since = None
        time.sleep(POLL)
    proc.kill()
    raise TimeoutError("case timed out")


def record(name: str) -> None:
    case_in = CASES / f"{name}.in"
    data = case_in.read_bytes()
    lines = data.splitlines(keepends=True)
    out_path = CASES / f"{name}.out"
    err_path = BUILD.parent / f"ums-{name}.err"
    with open(out_path, "wb") as out, open(err_path, "wb") as err:
        proc = subprocess.Popen(
            [
                "java",
                "-Dstdout.encoding=UTF-8",
                "-Duser.language=en",
                "-Duser.country=US",
                "-Dstderr.encoding=UTF-8",
                "-cp",
                str(BUILD),
                "tester.Tester",
            ],
            stdin=subprocess.PIPE,
            stdout=out,
            stderr=err,
            cwd=BUILD,
        )
        assert proc.stdin is not None
        fd = proc.stdin.fileno()
        for line in lines:
            if not wait_for_input_request(proc, fd):
                break
            try:
                proc.stdin.write(line)
                proc.stdin.flush()
            except BrokenPipeError:
                break
        else:
            wait_for_input_request(proc, fd)
        try:
            proc.stdin.close()
        except BrokenPipeError:
            pass
        code = proc.wait(timeout=CASE_TIMEOUT)
    first = ""
    for raw in err_path.read_text(encoding="utf-8", errors="replace").splitlines():
        if raw.startswith("Picked up "):
            continue
        first = raw
        break
    (CASES / f"{name}.exit").write_text(f"{code}\n{first}\n", encoding="utf-8")
    (CASES / f"{name}.today").write_text(f"{date.today().isoformat()}\n", encoding="utf-8")
    print(f"recorded {name}: exit {code} {first}")


def main(argv: list[str]) -> None:
    compile_java()
    names = argv or sorted(p.stem for p in CASES.glob("*.in"))
    for name in names:
        record(name)


if __name__ == "__main__":
    main(sys.argv[1:])
