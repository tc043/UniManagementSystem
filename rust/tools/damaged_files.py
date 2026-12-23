#!/usr/bin/env python3
"""Compare two builds of the program on damaged data files.

    python3 rust/tools/damaged_files.py A B [--seconds 45] [--seed N] [--jobs N]
    python3 rust/tools/damaged_files.py A B --only SEED [--save DIR]

A and B are each a binary or a quoted command line. The Java program is

    "java -XX:-UsePerfData -Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8
     -Duser.language=en -Duser.country=US -cp CLASSES tester.Tester"

with CLASSES as an absolute path, since each trial runs in a folder of its own.

A trial takes the data file that some recorded case left (rust/app-cases/*.saved),
changes it at random, and gives it to both programs with the input of another
case. All of stdout, the exit status, the first line of stderr and the data file
afterwards must be the same. Some changes leave a right file, so the programs
also run on odd data.

Each trial is made from its seed alone. The seeds count up from --seed, or from
a random number. The run stops after 5 trials that differ. --only runs one seed
again, and --save writes its data and input to DIR.
"""

import argparse
import os
import random
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import NamedTuple

CASES = Path(__file__).resolve().parents[1] / "app-cases"
DATA_FILE = "ums-data.txt"
TODAY = "2026-12-23"
TIMEOUT = 60
MAX_FAILURES = 5

# Values to put in a field. Some are right in some fields.
VALUES = (
    r"\- \\- \\ \ \x \t a\tb a\nb \u0041 yes no Yes open closed M F RDS REE ZZZ main ELECTIVE "
    "BACS1111 BAET4444 S000001 S000002 S000099 S1 s000001 S-00001 S0000001 G0001 G0002 G0009 T0001 "
    "T0009 0 -0 -0.0 1 -1 +1 01 24 2147483647 2147483648 -2147483648 60 60.0 60.00 1e3 1000.0 "
    "1.0E10 1.0E300 4.9E-324 NaN Infinity -Infinity 1e400 0x1p3 3.5d 3,5 ３ ٣ "
    "2024-02-29 2023-02-29 2024-2-29 0000-01-01 0001-01-01 9999-12-31 10000-01-01 +2024-01-01 "
    "2024-13-01 2024-01-32 ２０２４-01-01 é 学 😀 e\u0301 \u2028 \u0085 \ufeff \r \x00 \x1b[0m "
    "university registrant student group end"
).split(" ") + ["", " ", " 1", "1 ", "\u00a0", "Ann  Lee", "x" * 60]


def change(r: random.Random, parts: list[bytes], new: bytes) -> None:
    """Changes, drops, doubles or swaps some of the parts."""
    i, j = r.randrange(len(parts)), r.randrange(len(parts))
    kind = r.choice(["replace"] * 6 + ["drop", "copy", "swap", "byte", "insert"])
    if kind == "replace":
        parts[i] = new
    elif kind == "drop":
        del parts[i]
    elif kind == "copy":
        parts.insert(j, parts[i])
    elif kind == "swap":
        parts[i], parts[j] = parts[j], parts[i]
    elif kind == "insert":
        parts.insert(i, new)
    else:
        at = r.randrange(len(parts[i]) + 1)
        parts[i] = parts[i][:at] + bytes([r.randrange(256)]) + parts[i][at + 1 :]


def damage(r: random.Random, data: bytes) -> bytes:
    lines = data.split(b"\n")
    whole = list(lines)
    # By kind, so that not every trial changes a student or a course.
    kinds = sorted({line.split(b"\t")[0] for line in lines})
    for _ in range(r.choice([0, 1, 1, 1, 1, 2, 3, 8])):
        if not lines:
            break
        if r.random() < 0.2:
            change(r, lines, r.choice(whole))
            continue
        kind = r.choice(kinds)
        of_kind = [i for i, line in enumerate(lines) if line.split(b"\t")[0] == kind]
        i = r.choice(of_kind or range(len(lines)))
        fields = lines[i].split(b"\t")
        if of_kind and r.random() < 0.4:
            # What stands there in another line of the kind is often right here too.
            other = lines[r.choice(of_kind)].split(b"\t")
            at = r.randrange(len(fields))
            fields[at] = other[min(at, len(other) - 1)]
            lines[i] = b"\t".join(fields)
            continue
        if r.random() < 0.5:
            new = r.choice(VALUES).encode()
        else:
            new = r.choice(r.choice(whole).split(b"\t"))
        change(r, fields, new)
        lines[i] = b"\t".join(fields)
    data = b"\n".join(lines)
    if r.random() < 0.05:
        data = data[: r.randrange(len(data) + 1)]
    return data


class Trial(NamedTuple):
    data: bytes
    input: bytes


class Result(NamedTuple):
    stdout: bytes
    status: int
    stderr: str
    saved: bytes | None
    others: list[str]


def make(seed: int, saved: list[bytes], inputs: list[bytes]) -> Trial:
    r = random.Random(seed)
    return Trial(damage(r, r.choice(saved)), r.choice(inputs))


def run(command: list[str], trial: Trial) -> Result:
    # Java says on stderr that it picked the last two up.
    left_out = ("UMS_DATA", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")
    env = {k: v for k, v in os.environ.items() if k not in left_out}
    env["UMS_TODAY"] = TODAY
    with tempfile.TemporaryDirectory(prefix="ums-damaged-") as directory:
        data = Path(directory) / DATA_FILE
        data.write_bytes(trial.data)
        done = subprocess.run(
            command,
            input=trial.input,
            capture_output=True,
            cwd=directory,
            env=env,
            timeout=TIMEOUT,
        )
        saved = data.read_bytes() if data.exists() else None
        others = sorted(p.name for p in Path(directory).iterdir() if p != data)
    first = done.stderr.decode(errors="replace").split("\n")[0].rstrip("\r")
    return Result(done.stdout, done.returncode, first, saved, others)


def difference(a: Result, b: Result) -> str | None:
    for name, x, y in zip(Result._fields, a, b):
        if x == y:
            continue
        if isinstance(x, bytes) and isinstance(y, bytes):
            xs, ys = x.split(b"\n"), y.split(b"\n")
            i = next((i for i, (p, q) in enumerate(zip(xs, ys)) if p != q), None)
            if i is None:
                x, y = f"{len(xs)} lines", f"{len(ys)} lines"
            else:
                x, y, name = xs[i], ys[i], f"{name} line {i + 1}"
        return f"{name}:\n  A {str(x)[:300]}\n  B {str(y)[:300]}"
    return None


def command(text: str) -> list[str]:
    words = shlex.split(text)
    found = shutil.which(words[0])
    if found is None:
        sys.exit(f"cannot run {words[0]}")
    return [os.path.abspath(found), *words[1:]]


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("a", metavar="A")
    parser.add_argument("b", metavar="B")
    parser.add_argument("--seconds", type=float, default=45)
    parser.add_argument("--seed", type=int, default=random.randrange(10**9))
    parser.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    parser.add_argument("--only", type=int, metavar="SEED")
    parser.add_argument("--save", type=Path, metavar="DIR")
    args = parser.parse_args()
    a, b = command(args.a), command(args.b)
    saved = [p.read_bytes() for p in sorted(CASES.glob("*.saved"))]
    inputs = [p.read_bytes() for p in sorted(CASES.glob("*.in"))]
    if not saved:
        sys.exit(f"no .saved files in {CASES}")

    def compare(seed: int) -> tuple[int, Result, str | None]:
        trial = make(seed, saved, inputs)
        first, second = run(a, trial), run(b, trial)
        return seed, first, difference(first, second)

    if args.only is not None:
        if args.save:
            trial = make(args.only, saved, inputs)
            args.save.mkdir(parents=True, exist_ok=True)
            (args.save / DATA_FILE).write_bytes(trial.data)
            (args.save / "input.txt").write_bytes(trial.input)
        sys.exit(compare(args.only)[2])

    end = time.monotonic() + args.seconds
    done = loaded = refused = crashed = failures = 0
    seed = args.seed
    with ThreadPoolExecutor(args.jobs) as pool:
        while time.monotonic() < end and failures < MAX_FAILURES:
            batch = range(seed, seed + 4 * args.jobs)
            seed = batch.stop
            for number, result, problem in pool.map(compare, batch):
                done += 1
                loaded += b"Loaded the data in" in result.stdout
                refused += b"is damaged. Repair it" in result.stdout
                crashed += result.stderr != ""
                if problem:
                    failures += 1
                    print(f"seed {number} differs in {problem}")
    print(
        f"{done} files from seed {args.seed}: {failures} differ. "
        f"{loaded} loaded, {refused} refused, {crashed} ended in an exception."
    )
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
