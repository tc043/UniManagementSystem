#!/usr/bin/env python3
"""Compare two builds of the program on random console sessions.

    python3 rattle/tools/random_sessions.py A B [--seconds 45] [--seed N] [--jobs N]
    python3 rattle/tools/random_sessions.py A B --only SEED [--save FILE]

A and B are each a binary or a quoted command line. The Java program ignores
UMS_TODAY, so comparing with it also needs --today-is-now:

    python3 rattle/tools/random_sessions.py --today-is-now rattle/build/app \\
        "java -Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8 -Duser.language=en
         -Duser.country=US -cp CLASSES tester.Tester"

Each session is made from its seed alone. The seeds count up from --seed, or
from a random number. Both programs get the same input, and all of stdout, the
exit status and the first line of stderr must be the same. The run stops after 5
sessions that differ. --only runs one seed again, and writes its input to stdout
or to FILE. A seed gives the same session only while this file stays the same.

The last line says how much the sessions reached. The four subsystems have 26
menus, and 1,000 sessions reach all of them and about 135 messages. Far lower
numbers mean that the sessions no longer fit the program.
"""

import argparse
import os
import random
import re
import shlex
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from itertools import zip_longest
from pathlib import Path
from typing import Callable, NamedTuple

TIMEOUT = 60
MAX_FAILURES = 5
# Some of the seeded fees are overdue on this day, one is due, and one is not due yet.
TODAY = "2024-05-12"

# ---------------------------------------------------------------- what to type

BAD_NUMBERS = (
    "abc -1 1,000 2147483647 2147483648 99999999999 1e400 NaN Infinity 0x1.8p1 3.5.1 1_000 +5 "
    "٣ ３ 𝟏 ४.५"
).split() + ["", " 2 "]
OTHER = (
    "x Q 0 - done cancel null 31-03-2024 2024-02-30 29/02/2025 RDS,RSW bacs1111,bacs2222 a@b @"
).split() + ["", " ", "word " * 60, "Z" * 300]
# Special letter cases, surrogate pairs, joined and combining characters, and digits, spaces
# and controls that are not plain ASCII.
ODD = "😀 𝐀 👨‍👩‍👧 🇲🇾 é e\u0301 ñ ß ſ İ ı Σ ς ŉ ﬁ ǆ \u212a 中 ก็ ٣ ३ 𝟏".split(" ")
ODD += ["\t", "\u00a0", "\u3000", "\u200d", "\ufeff", "\ufffd", "\x00", "\x1b"]
# These end a line for Java's Scanner.
LINE_ENDS = ["\r", "\u0085", "\u2028", "\u2029"]

Slot = Callable[[random.Random], str]


def text(r: random.Random) -> str:
    odd = ODD + LINE_ENDS if r.random() < 0.05 else ODD
    pick = [r.choice(["aB3 .@:,-%", odd]) for _ in range(r.randint(1, 30))]
    return "".join(r.choice(characters) for characters in pick)


def one_of(choices: str) -> Slot:
    """One of the choices, which are separated by "; "."""
    return lambda r: r.choice(choices.split("; "))


def course(prefixes: list[str]) -> Slot:
    return lambda r: r.choice(prefixes) + str(r.choice([1, 1, 2, 3, 4, 5, 6]) * 1111)


def number(prefix: str, width: int, last: int) -> Slot:
    """An ID, most often one of the first, so that a session comes back to the same ones."""
    return lambda r: f"{prefix}{r.choice([1, 1, 2, r.randint(1, last)]):0{width}}"


# The seed data comes from rust/app/src/dao.rs: the programmes and courses of each faculty here.
FACULTIES = {"focs": (["RDS", "RSW"], "BACS"), "foet": (["REE", "RME"], "BAET")}

# What a word in a script below stands for. A space in the answer begins a new line, and "_" is
# a space. Any other word is typed as it is.
SLOTS: dict[str, Slot] = {
    "ENTER": one_of(""),
    "YN": one_of("y; y; Y; n"),
    "YES": one_of("yes; yes; YES; no; yeſ"),
    "DIGIT": one_of("1; 2; 3; 4; 5; 6"),
    "COUNT": one_of("1; 2; 3; 30; 100; 101"),
    "PRICE": one_of(
        "777; 1080.0; 0; 0.125; 1.005; 12.5f; 1e3; 1e10; 1e22; 0x1p4; .5; -0; 99999.995"
    ),
    "FEE": one_of("0; -; 500; 2000; 2634"),
    "CGPA": one_of("4; 0; 3.75; 2.5; 3.005; 4.0000001"),
    "AGE": one_of("30; 50; 25; 31"),
    "SEX": one_of("m; f; M; F"),
    "KIND": one_of("main; elective; Repeat"),
    "LEVEL": one_of("degree; master; Doctorate; none"),
    "LESSON": one_of("lecture; tutorial; Practical"),
    # A student's name has at most 24 characters.
    "PERSON": one_of(
        "Emily_Wong; Alice_Tan; bob; Exactly_Twenty_Four_Char; Twenty_Five_Characters_Xy"
    ),
    "EMAIL": lambda r: r.choice(["a@b.com", text(r) + "@" + text(r)]).replace(" ", "_"),
    "TITLE": lambda r: r.choice(["Test Name", text(r)]).replace(" ", "_"),
    "PROG": one_of("RDS; RDS; RSW; REE; RME"),
    "COURSE": course(["BACS", "BAET"]),
    "COURSES": one_of("bacs1111; BACS4444,_bacs5555; bacs2222,BACS1111,bacs2222,,x; BAET2222"),
    "NEWPROG": one_of("XYA; XYB; zzz"),
    "NEWCOURSE": one_of("ABCD1234; bacs7777; BAET0000"),
    "STUDENT": number("S", 6, 15),
    "GROUP": number("G", 4, 8),
    "TUTOR": number("T", 4, 7),
    "TUTORNAME": one_of("CHAN_WEI_KIEN; CHONG_WEI_LE; Kong_Jia_Xin; yap_jie_ying"),
    # A programme and one of its groups, with a member in SEAT. G0005 and G0006 are new groups.
    "PLACE": one_of(
        "RDS G0001; RDS G0001; RSW G0002; REE G0003; RME G0004; RDS G0005; RDS G0006; RSW G0005"
    ),
    "SEAT": one_of("RDS G0001 S000001; RDS G0001 S000002; RSW G0002 S000003"),
    # A student without courses, how many electives to take, and which. REE has no electives.
    "ENROL": one_of(
        "S000005 1 BAET2222; S000005 2 BAET6666 BAET6666 BAET2222; S000006 1 BACS5555; "
        "S000007 1 BACS2222; S000008; S000009 1 BACS5555; S000010; S000011 1 BACS2222"
    ),
}
for _name, (_programmes, _prefix) in FACULTIES.items():
    SLOTS[f"{_name}-prog"] = one_of("; ".join(_programmes))
    SLOTS[f"{_name}-course"] = course([_prefix])


class Area(NamedTuple):
    """A menu: the lines from the top menu to it, the lines back, and the scripts to play in it.

    The scripts are separated by "; ". "?" after a word marks a prompt that asks again after a
    bad answer, and "*" one that asks for an R first.
    """

    way_in: str
    way_out: str
    scripts: str


REGISTRANT = "PERSON* EMAIL* PROG* SEX* CGPA* YN YN"
COURSE_DETAILS = "TITLE? KIND? PRICE? DIGIT? YES"
AREAS = [
    # Student registration
    Area(
        "1 1 1",
        "6 4 4",
        f"1 {REGISTRANT}; 3 {REGISTRANT}; 2 YN y YN y YN n; 2{' y' * 26}; 4 ENTER; 5 YN",
    ),
    Area(
        "1 1 2",
        "3 4 4",
        "1 1 2 3 4 5 x; 1 DIGIT DIGIT x; 2 STUDENT 1 1 PERSON* YN; 2 STUDENT 1 2 EMAIL* YN; "
        "2 STUDENT 2 1 YN; 2 STUDENT 2 2 YN; 2 STUDENT 1 x x",
    ),
    Area(
        "1 1 3",
        "5 4 4",
        "1 ENTER; 2 STUDENT YN; 2 STUDENT y 1 ENTER; 3 STUDENT YN; 4 STUDENT YN; "
        "2 S000001 y 2 S000011 y 2 S000012 y 2 S000002 y 2 ENTER",
    ),
    Area(
        "1 2",
        "6 4",
        "1 ENROL YN; 1 STUDENT; 2 STUDENT COURSE YN; 2 STUDENT 0 YN; 3 STUDENT ENTER; 5 ENTER; "
        "4 PROG PROG 0 FEE? FEE? DIGIT COURSES; 4 0 0 0 0 COURSES",
    ),
    Area("1 3", "3 4", "1 ENTER; 2 ENTER"),
    Area("1", "4", "1 2 2 S000008 2 2 y 3 4 2 2 S000008 6"),
    # Programmes and courses
    Area("2", "6", "3 ENTER; 4 COURSE; 5 ENTER"),
    # Tutorial groups
    Area(
        "3 1 1",
        "5 4 4",
        "1 PROG COUNT YN; 2 PLACE YN; 3 PLACE GROUP COUNT YN; 4 PLACE COUNT YN; "
        "1 RDS 2 y 3 RDS G0001 G0005 COUNT YN",
    ),
    Area(
        "3 1 2",
        "4 4 4",
        "1 SEAT YN; 2 PLACE STUDENT YN; 3 PLACE YN; 1 SEAT y 3 SEAT; "
        "1 RDS G0001 S000001 y 2 RDS G0001 STUDENT YN 3 RDS G0001 YN",
    ),
    Area("3 1 3", "x 4 4", "1 ENTER; 2 PROG ENTER"),
    Area(
        "3 2",
        "7 4",
        "1 PLACE YN YN YN n; 2 SEAT YN; 3 SEAT GROUP YN; 4 PLACE ENTER; 5 SEAT ENTER; "
        "6 1 RDS y y YN y YN n 3 1 RDS G0001 y y YN n 3 RDS G0001 STUDENT GROUP YN",
    ),
    Area("3 2 6", "3 7 4", "1 PROG YN y YN y YN n; 2 PROG"),
    Area("3 3", "3 4", "1 ENTER; 2 ENTER"),
    Area(
        "3",
        "4",
        "1 1 1 RDS 2 y 4 RDS G0005 1 y 5 4 2 3 RDS G0001 S000001 G0005 y "
        "3 RDS G0001 S000002 G0005 YN 3 RDS G0001 S000002 G0006 YN 7; "
        "1 1 4 RDS G0001 2 y 5 4 2 6 1 RDS y n 3 1 RDS G0001 7",
    ),
    # Teaching assignment
    Area("4 1", "5 4", "1 TUTOR GROUP y YN GROUP YN n; 2"),
    Area("4 1 3", "3 5 4", "1 TUTOR; 2"),
    Area("4 1 4", "7 5 4", "1; 2 TUTOR; 3 TUTORNAME; 4 AGE; 5 SEX; 6 LEVEL"),
    Area(
        "4 2",
        "5 4",
        "1 TUTOR COURSE LESSON? YN; 2 GROUP COURSE TUTOR YN; 2 G0001 BACS1111 T0001 YN; 4",
    ),
    Area("4 2 3", "3 5 4", "1 COURSE; 2"),
    Area("4 3", "3 4", "1 ENTER; 2 ENTER"),
]
# The menus that each faculty has.
for _menu, (_name, (_programmes, _prefix)) in enumerate(FACULTIES.items(), 1):
    _prog, _course = f"{_name}-prog", f"{_name}-course"
    _every_programme = " ".join(f"2 {p} yes" for p in _programmes)
    _every_course = " ".join(f"2 {_prefix}{n * 1111} yes" for n in range(1, 7))
    AREAS += [
        Area(
            f"2 {_menu} 1",
            "9 3 6",
            f"1 NEWPROG? TITLE YES; 1 PROG; 2 {_prog} YES; 3 {_prog} NEWPROG? TITLE YES; "
            f"3 NEWPROG NEWPROG? TITLE YES; 4; 5 {_prog} {_course} {_course} done; "
            f"5 NEWPROG {_course} COURSE done; 6 {_prog} {_course} YES; 6 NEWPROG; 7; 8 ENTER; "
            f"{_every_programme} 6 4",
        ),
        Area(
            f"2 {_menu} 2",
            "7 3 6",
            f"1 NEWCOURSE? {COURSE_DETAILS}; 3 {_course} {_course}? {COURSE_DETAILS}; "
            f"3 {_course} NEWCOURSE? {COURSE_DETAILS}; 3 NEWCOURSE {_course}? {COURSE_DETAILS}; "
            f"2 {_course} YES; 5 ENTER; 6 ENTER; {_every_course}",
        ),
        Area(
            f"2 {_menu} 2 4",
            "5 7 3 6",
            f"1 {_course} DIGIT? DIGIT DIGIT done; 2 {_course} DIGIT; 2 {_course} cancel; "
            "3; 4 ENTER",
        ),
    ]


def mistake(r: random.Random) -> str:
    return r.choice([text(r), r.choice(BAD_NUMBERS), r.choice(OTHER), str(r.randint(0, 10))])


def play(r: random.Random, script: str, mistakes: float) -> list[str]:
    lines = []
    for word in script.split(" "):
        slot = word.rstrip("?*")
        if word != slot and r.random() < max(mistakes, 0.1):
            lines += [mistake(r)] + ["r"] * word.endswith("*")
        answer = SLOTS[slot](r) if slot in SLOTS else slot
        for line in answer.split(" "):
            line = line.replace("_", " ")
            chance = r.random()
            if chance < mistakes:  # replace the line, drop it or add one before it
                lines += r.choice([[mistake(r)], [], [mistake(r), line]])
            elif chance > 0.9:
                lines.append(r.choice([line.lower(), line.upper(), f" {line} "]))
            else:
                lines.append(line)
    return lines


def session(seed: int) -> bytes:
    """One session: visits to random menus, with few or many mistakes, and at times only noise."""
    r = random.Random(seed)
    mistakes = r.choice([0, 0.01, 0.03, 0.1])
    lines = []
    for _ in range(r.randint(3, 15)):
        area = r.choice(AREAS)
        lines += area.way_in.split()
        for _ in range(r.randint(1, 8)):
            lines += play(r, r.choice(area.scripts.split("; ")), mistakes)
        lines += area.way_out.split()
    if r.random() < 0.2:
        lines += r.choice(AREAS).way_in.split()
        words = list(SLOTS)
        for _ in range(r.randint(50, 500)):
            if r.random() < 0.5:
                lines.append(str(r.randint(1, 9)))
            else:
                lines += play(r, r.choice(["YN", r.choice(words)]), 0.2)
    if r.random() < 0.7:
        lines.append("5")
    end = r.choice(["\n", "\n", "\n", "\r\n"])
    return (end.join(lines) + r.choice([end, end, ""])).encode()


# ---------------------------------------------------------------- run and compare


class Result(NamedTuple):
    stdout: bytes
    status: int
    error: str


def run(command: list[str], typed: bytes, env: dict[str, str]) -> Result | None:
    """What the program did, or None when it was still running after TIMEOUT."""
    try:
        done = subprocess.run(command, input=typed, capture_output=True, env=env, timeout=TIMEOUT)
    except subprocess.TimeoutExpired:
        return None
    errors = done.stderr.decode("utf-8", errors="replace").splitlines()
    # The JVM reports JAVA_TOOL_OPTIONS there first.
    error = next((line for line in errors if not line.startswith("Picked up ")), "")
    return Result(done.stdout, done.returncode, error)


def differences(a: Result | None, b: Result | None) -> list[str]:
    if a is None or b is None:
        late = [name for name, result in (("A", a), ("B", b)) if result is None]
        return [f"{name} was still running after {TIMEOUT} seconds" for name in late]
    problems = []
    if a.stdout != b.stdout:
        pairs = zip_longest(a.stdout.split(b"\n"), b.stdout.split(b"\n"))
        line, (x, y) = next((n, pair) for n, pair in enumerate(pairs, 1) if pair[0] != pair[1])
        problems += [f"stdout line {line}, A: {x!r}", f"stdout line {line}, B: {y!r}"]
    if a.status != b.status:
        problems.append(f"exit status, A: {a.status}, B: {b.status}")
    if a.error != b.error:
        problems += [f"stderr, A: {a.error!r}", f"stderr, B: {b.error!r}"]
    return problems


def reached(stdout: bytes) -> tuple[set[str], set[str]]:
    """The titles of the subsystem menus and the messages in the output."""
    shown = stdout.decode("utf-8", errors="replace")
    menus = set(re.findall(r"^:: (.+) ::\n\n 1\. ", shown, re.MULTILINE))
    menus.discard("University Management System")
    # Without the names and numbers in it, or each typed name would count as a new message.
    names = r"'.*?'|(?<=in course ).*(?=\.)|(?<=Course with ID ).*(?= not found)|\w*\d\w*"
    found = re.findall(r"Message: ([^\n\x1b]*)\n*\x1b\[0m", shown)
    messages = {re.sub(names, "#", message).strip() for message in found}
    return menus, messages


def command(argument: str) -> list[str]:
    path = Path(argument)
    words = [str(path.resolve())] if path.is_file() else shlex.split(argument)
    if not words or shutil.which(words[0]) is None:
        raise argparse.ArgumentTypeError(f"cannot run {argument!r}")
    return words


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("a", metavar="A", type=command)
    parser.add_argument("b", metavar="B", type=command)
    option = parser.add_argument
    option("--seconds", type=float, default=45, help="how long to go on (default: 45)")
    option("--seed", type=int, help="the first seed (default: random)")
    option("--jobs", type=int, default=os.cpu_count() or 1, help="default: one per core")
    option("--only", type=int, metavar="SEED", help="run this one, and write its input to stdout")
    option("--save", type=Path, metavar="FILE", help="with --only: write the input here instead")
    option("--today-is-now", action="store_true", help=f"leave UMS_TODAY unset, not {TODAY}")
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error("--jobs must be 1 or more")
    if args.save and args.only is None:
        parser.error("--save needs --only")
    env = {name: value for name, value in os.environ.items() if name != "UMS_TODAY"}
    if not args.today_is_now:
        env["UMS_TODAY"] = TODAY

    def compare(seed: int) -> tuple[list[str], Result | None]:
        typed = session(seed)
        a, b = run(args.a, typed, env), run(args.b, typed, env)
        return differences(a, b), a or b

    if args.only is not None:
        if args.save:
            args.save.write_bytes(session(args.only))
        else:
            sys.stdout.buffer.write(session(args.only))
            sys.stdout.flush()
        problems, _ = compare(args.only)
        print(f"--- seed {args.only}", *problems or ["no difference"], sep="\n", file=sys.stderr)
        return 1 if problems else 0

    first = random.randrange(10**9) if args.seed is None else args.seed
    ran = failed = 0
    menus: set[str] = set()
    messages: set[str] = set()
    stop = time.monotonic() + args.seconds
    with ThreadPoolExecutor(args.jobs) as pool:
        while failed < MAX_FAILURES and (ran == 0 or time.monotonic() < stop):
            seeds = range(first + ran, first + ran + 4 * args.jobs)
            for seed, (problems, result) in zip(seeds, pool.map(compare, seeds)):
                ran += 1
                if result:
                    new_menus, new_messages = reached(result.stdout)
                    menus |= new_menus
                    messages |= new_messages
                if problems:
                    failed += 1
                    print(f"--- seed {seed}", *problems, sep="\n", flush=True)
                    if failed == MAX_FAILURES:
                        break
    print(f"{ran - failed} of {ran} sessions are the same, from seed {first}")
    print(f"They reached {len(menus)} subsystem menus and {len(messages)} different messages")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
