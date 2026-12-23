#!/usr/bin/env python3
"""Compare two builds of the program on random console sessions, or restart one.

    python3 rattle/tools/random_sessions.py A B [--rules] [--seconds 45] [--seed N] [--jobs N]
    python3 rattle/tools/random_sessions.py --restart A [B] [the same options]
    python3 rattle/tools/random_sessions.py .. --only SEED [--save FILE]

A and B are each a binary or a quoted command line, such as the Java program:

    python3 rattle/tools/random_sessions.py rattle/build/app \\
        "java -XX:-UsePerfData -Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8
         -Duser.language=en -Duser.country=US -cp CLASSES tester.Tester"

Each session is made from its seed alone. The seeds count up from --seed, or
from a random number. Every run has an empty directory of its own. The run stops
after 5 sessions with a problem. --only runs one seed again, and writes its input
to stdout or to FILE. A seed gives the same session only while this file stays
the same.

With A and B, both get the same input, and all of stdout, the exit status, the
first line of stderr and the files left behind must be the same. Then both start
again from the data file that A left, as it is or damaged, with another input.

--rules also checks the files that the sessions leave, and A's reports on them, with
tools/rules.py: whether the data is right, and not only the same in both programs.

--restart shows that saving forgets nothing. It plays a session in one go, and
again with an exit and a new start at one or more of its top menus. From each new
start on, the output must be the same, and so must the last data file. To know
what the program had read before a menu, it plays shorter and shorter sessions. B
can do that, which is faster when A is the Java program: it shows the same menus.

The last lines say how much was reached. The four subsystems have 26 menus, and
1,000 sessions reach all of them and about 155 messages. Far lower numbers mean
that the sessions no longer fit the program. --restart counts the restarts from a
file that held a waiting list, a representative and so on. It fails when 300 or
more sessions never had one of these.
"""

import argparse
import bisect
import os
import random
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from collections import Counter, deque
from concurrent.futures import Future, ThreadPoolExecutor
from itertools import zip_longest
from pathlib import Path
from typing import Callable, NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
import rules  # noqa: E402

TIMEOUT = 60
MAX_FAILURES = 5
# Some of the seeded fees are overdue on this day, one is due, and one is not due yet.
TODAY = "2024-05-12"
DATA = "ums-data.txt"
# A program writes its data file at each menu that follows a change. On a disk that takes most of
# the time.
IN_MEMORY = "/dev/shm" if os.access("/dev/shm", os.W_OK) else None

# ---------------------------------------------------------------- what to type

BAD_NUMBERS = (
    "abc -1 1,000 100000.01 2147483647 2147483648 99999999999 1e400 NaN Infinity 0x1.8p1 3.5.1 1_000 +5 "
    "٣ ３ 𝟏 ४.५"
).split() + ["", " 2 "]
OTHER = (
    "x Q 0 - done cancel null 31-03-2024 2024-02-30 29/02/2025 RDS,RSW bacs1111,bacs2222 a@b @"
).split() + ["", " ", "word " * 60, "Z" * 300]
# Special letter cases, surrogate pairs, joined and combining characters, and digits, spaces
# and controls that are not plain ASCII.
ODD = "😀 𝐀 👨‍👩‍👧 🇲🇾 é e\u0301 ñ ß ſ İ ı Σ ς ŉ ﬁ ǆ \u212a 中 ก็ ٣ ३ 𝟏".split(" ")
ODD += ["\t", "\u00a0", "\u3000", "\u200d", "\ufeff", "\ufffd", "\x00", "\x1b"]
# These end a line for Java's Scanner, as "\n" and "\r\n" do.
LINE_ENDS = ["\r", "\u0085", "\u2028", "\u2029"]

Slot = Callable[[random.Random], str]


def text(r: random.Random) -> str:
    odd = ODD + LINE_ENDS if r.random() < 0.05 else ODD
    pick = [r.choice(["aB3 .@:,-%\\", odd]) for _ in range(r.randint(1, 30))]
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
    # The prompt asks again after any other answer, so play() types one at times.
    "YN": one_of("y; y; Y; yes; YES; yeſ; n; No"),
    "DIGIT": one_of("1; 2; 3; 4; 5; 6"),
    "COUNT": one_of("1; 2; 3; 30; 100; 101"),
    "PRICE": one_of(
        "777; 1080.0; 0; 0.125; 1.005; 12.5f; 1e3; 1e5; 0x1p4; .5; -0; 99999.995"
    ),
    "FEE": one_of("0; -; 500; 2000; 2634"),
    "CGPA": one_of("4; 0; 3.75; 2.5; 3.005; 4.0000001; -0"),
    "AGE": one_of("30; 50; 25; 18; 100"),
    "SEX": one_of("m; f; M; F"),
    "KIND": one_of("main; elective; Repeat"),
    "LEVEL": one_of("degree; master; Doctorate; none"),
    "LESSON": one_of("lecture; tutorial; Practical"),
    # A student's name has at most 24 characters.
    "PERSON": one_of(
        "Emily_Wong; Alice_Tan; bob; _; Exactly_Twenty_Four_Char; Twenty_Five_Characters_Xy"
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
    "TUTOR": number("T", 4, 9),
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
    bad answer, and "*" one that asks for an R first. YN needs none.
    """

    way_in: str
    way_out: str
    scripts: str


REGISTRANT = "PERSON* EMAIL* PROG* SEX* CGPA* YN YN"
COURSE_DETAILS = "TITLE? KIND? PRICE? DIGIT? YN"
AREAS = [
    # Student registration
    Area(
        "1 1 1",
        "6 4 4",
        f"1 {REGISTRANT}; 3 {REGISTRANT}; 2 YN y YN y YN n; 2{' y' * 26}; 4 ENTER; 5 YN; "
        "5 y; 1 bob a@b.com PROG f 3.75 y y",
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
        "2 S000001 y 2 S000011 y 2 S000012 y 2 S000002 y 2 ENTER; 2 S000002 y 4 S000002 y; "
        "2 STUDENT y 3 STUDENT y",
    ),
    Area(
        "1 2",
        "6 4",
        "1 ENROL YN; 1 ENROL y; 1 STUDENT; 2 STUDENT COURSE YN; 2 STUDENT 0 YN; 3 STUDENT ENTER; 5 ENTER; "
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
        "1 RDS 2 y 3 RDS G0001 G0005 COUNT YN; "
        # A tutor for each course of a new group
        "1 RDS 1 y 5 4 4 4 2 2 G0005 BACS1111 T0001 y 2 G0005 BACS1111 1 T0003 BACS2222 lecture y "
        "2 G0005 COURSE TUTOR YN 2 G0005 BACS2222 T0003 YN 2 GROUP COURSE TUTOR YN 5 4 3 1 1",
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
    Area(
        "4 1",
        "7 4",
        "1 TUTOR GROUP y YN GROUP YN n; 2; 5 TITLE* AGE* SEX* LEVEL* YN; 6 TUTOR YN; "
        f"5 bob 30 f master y 6 T0007 YN; {' '.join(f'6 T{n:04} y' for n in range(1, 7))}",
    ),
    Area("4 1 3", "3 7 4", "1 TUTOR; 2"),
    Area("4 1 4", "7 7 4", "1; 2 TUTOR; 3 TUTORNAME; 4 AGE; 5 SEX; 6 LEVEL"),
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
    _every_programme = " ".join(f"2 {p} y" for p in _programmes)
    _every_course = " ".join(f"2 {_prefix}{n * 1111} y" for n in range(1, 7))
    AREAS += [
        Area(
            f"2 {_menu} 1",
            "9 3 6",
            f"1 NEWPROG? TITLE YN; 1 PROG; 2 {_prog} YN; 3 {_prog} NEWPROG? TITLE YN; "
            f"3 NEWPROG NEWPROG? TITLE YN; 4; 5 {_prog} {_course} {_course} done; "
            f"5 NEWPROG {_course} COURSE done; 6 {_prog} {_course} YN; 6 NEWPROG; 7; 8 ENTER; "
            f"1 XYA TITLE y 2 XYA YN; "
            f"{_every_programme} 6 4",
        ),
        Area(
            f"2 {_menu} 2",
            "7 3 6",
            f"1 NEWCOURSE? {COURSE_DETAILS}; 3 {_course} {_course}? {COURSE_DETAILS}; "
            f"3 {_course} NEWCOURSE? {COURSE_DETAILS}; 3 NEWCOURSE {_course}? {COURSE_DETAILS}; "
            f"2 {_course} YN; 5 ENTER; 6 ENTER; 1 ABCD1234 TITLE KIND PRICE 3 y 2 ABCD1234 YN; "
            f"{_every_course}",
        ),
        Area(
            f"2 {_menu} 2 4",
            "5 7 3 6",
            f"1 {_course} DIGIT? DIGIT DIGIT done; 2 {_course} DIGIT; 2 {_course} cancel; "
            "3; 4 ENTER",
        ),
    ]
# What only shows the data, by the way to its menu: together, nearly all of it.
SHOWING = {
    "1 1 1": "4 ENTER; 5 n",
    "1 1 2": "1 1 2 3 4 5 x",
    "1 1 3": "1 ENTER",
    "1 2": "3 S000001 ENTER; 3 S000006 ENTER; 5 ENTER",
    "1 3": "1 ENTER; 2 ENTER",
    "2": "3 ENTER; 5 ENTER",
    "2 1 1": "4; 7; 8 ENTER",
    "2 2 1": "4; 7; 8 ENTER",
    "2 1 2 4": "3; 4 ENTER",
    "2 2 2 4": "3; 4 ENTER",
    "3 1 3": "1 ENTER; 2 RDS ENTER; 2 RSW ENTER",
    "3 2": "4 RDS G0001 ENTER; 5 RDS G0001 S000001 ENTER",
    "3 2 6": "2 RDS; 2 RSW; 2 REE; 2 RME",
    "3 3": "1 ENTER; 2 ENTER",
    "4 1": "2",
    "4 1 3": "2",
    "4 2": "4",
    "4 3": "1 ENTER; 2 ENTER",
}


def mistake(r: random.Random) -> str:
    return r.choice([text(r), r.choice(BAD_NUMBERS), r.choice(OTHER), str(r.randint(0, 10))])


def play(r: random.Random, script: str, mistakes: float) -> list[str]:
    lines = []
    for word in script.split(" "):
        slot = word.rstrip("?*")
        asks_again = word != slot or slot == "YN"
        if asks_again and r.random() < max(mistakes, 0.1):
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
    """One session: visits to random menus, with few or many mistakes. Then, at times, a look at
    all the data, and only noise."""
    r = random.Random(seed)
    mistakes = r.choice([0, 0.01, 0.03, 0.1])
    lines = []
    for _ in range(r.randint(3, 15)):
        area = r.choice(AREAS)
        lines += area.way_in.split()
        for _ in range(r.randint(1, 8)):
            lines += play(r, r.choice(area.scripts.split("; ")), mistakes)
        lines += area.way_out.split()
    if r.random() < 0.7:
        areas = [area for area in AREAS if area.way_in in SHOWING]
        for area in r.sample(areas, len(areas)):
            lines += area.way_in.split()
            for script in SHOWING[area.way_in].split("; "):
                lines += play(r, script, 0)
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
    files: dict[str, bytes]


def run(command: list[str], typed: bytes, data: bytes | None = None) -> Result | None:
    """What the program did, or None when it was still running after TIMEOUT."""
    env = {**os.environ, "UMS_TODAY": TODAY}
    env.pop("UMS_DATA", None)
    with tempfile.TemporaryDirectory(prefix="ums-session-", dir=IN_MEMORY) as folder:
        if data is not None:
            Path(folder, DATA).write_bytes(data)
        try:
            done = subprocess.run(
                command, input=typed, capture_output=True, env=env, cwd=folder, timeout=TIMEOUT
            )
        except subprocess.TimeoutExpired:
            return None
        files = {path.name: path.read_bytes() for path in Path(folder).iterdir()}
    errors = done.stderr.decode("utf-8", errors="replace").splitlines()
    # The JVM reports JAVA_TOOL_OPTIONS there first.
    error = next((line for line in errors if not line.startswith("Picked up ")), "")
    return Result(done.stdout, done.returncode, error, files)


def first_difference(what: str, x: bytes, y: bytes, names: tuple[str, str]) -> list[str]:
    if x == y:
        return []
    pairs = zip_longest(x.split(b"\n"), y.split(b"\n"))
    line, pair = next((n, pair) for n, pair in enumerate(pairs, 1) if pair[0] != pair[1])
    return [f"{what} line {line}, {name}: {text!r}" for name, text in zip(names, pair)]


def differences(
    a: Result | None, b: Result | None, names: tuple[str, str] = ("A", "B")
) -> list[str]:
    if a is None or b is None:
        late = [name for name, result in zip(names, (a, b)) if result is None]
        return [f"{name} was still running after {TIMEOUT} seconds" for name in late]
    problems = first_difference("stdout", a.stdout, b.stdout, names)
    if a.status != b.status:
        problems.append(f"exit status, {names[0]}: {a.status}, {names[1]}: {b.status}")
    if a.error != b.error:
        problems += [f"stderr, {names[0]}: {a.error!r}", f"stderr, {names[1]}: {b.error!r}"]
    for file in sorted(a.files.keys() | b.files.keys()):
        if file in a.files and file in b.files:
            problems += first_difference(file, a.files[file], b.files[file], names)
        else:
            problems.append(f"only {names[0] if file in a.files else names[1]} left a file {file}")
    return problems


def damage(r: random.Random, data: bytes) -> bytes:
    """The data file with one to three changes. Some leave it right."""
    lines = data.decode().split("\n")
    fields = [field for line in lines for field in line.split("\t")]
    for _ in range(r.choice([1, 1, 1, 2, 3])):
        line = r.randrange(len(lines))
        what = r.random()
        if what < 0.08:
            del lines[line]
        elif what < 0.16:
            lines.insert(line, r.choice(lines))
        elif what < 0.22:
            other = r.randrange(len(lines))
            lines[line], lines[other] = lines[other], lines[line]
        elif what < 0.26:
            del lines[line + 1 :]
            lines[line] = lines[line][: r.randint(0, len(lines[line]))]
        else:
            row = lines[line].split("\t")
            field = r.randrange(len(row))
            old = row[field]
            if what < 0.32:
                del row[field]
            elif what < 0.4:
                row.insert(field, r.choice(fields))
            else:
                row[field] = r.choice(
                    [
                        r.choice(fields),
                        r.choice(fields),
                        r.choice(BAD_NUMBERS + OTHER),
                        r.choice(["", "\\-", "\\", "\\x", "yes", "no", "2024-02-30", "2024-5-01"]),
                        r.choice([old + " ", old + "\\", old + "\r", old[1:], "+" + old, "0" + old]),
                        r.choice([old.lower(), old.upper(), old + ".0", old + "0", text(r)]),
                        str(r.randint(-1, 20)),
                    ]
                )
            lines[line] = "\t".join(row)
        if not lines:
            break
    changed = "\n".join(lines).encode()
    if r.random() < 0.05:
        place = r.randint(0, len(changed))
        changed = changed[:place] + r.choice([b"\xff", b"\xc3", b"\xf0\x9f", b"\0"]) + changed[place:]
    return changed


class Outcome(NamedTuple):
    problems: list[str]
    shown: list[bytes] = []  # what the program printed
    counts: dict[str, int] = {}  # what to add up over all sessions


def broken_rules(program: list[str], saved: bytes) -> tuple[list[str], Counter[str]]:
    """The breaks in a data file that are not known, and how many rules in it are known to break."""
    try:
        found = rules.check(saved, program)
    except (ValueError, IndexError, KeyError, subprocess.TimeoutExpired) as problem:
        return [f"tools/rules.py cannot check the data file: {problem}"], Counter()
    new = [f"breaks the rule {one.rule}: {one.text}" for one in found if not rules.known(one)]
    open_rules = {one.rule for one in found if one.rule in rules.OPEN and not rules.in_sample(one)}
    return new, Counter(f"files that break {name}, a rule not kept yet" for name in sorted(open_rules))


def compare(programs: list[list[str]], seed: int, with_rules: bool) -> Outcome:
    """One session on both programs, then another from the data file it left."""
    typed = session(seed)
    a, b = (run(program, typed) for program in programs)
    problems = differences(a, b)
    if problems or a is None or DATA not in a.files:
        return Outcome(problems, [a.stdout] if a else [])
    r = random.Random(f"{seed} again")
    saved = a.files[DATA]
    counts: Counter[str] = Counter()
    if with_rules:
        problems, counts = broken_rules(programs[0], saved)
        counts["files checked for broken rules"] = 1
        if problems:
            return Outcome(problems, [a.stdout], counts)
    data = damage(r, saved) if r.random() < 0.7 else saved
    typed = session(r.randrange(10**9))
    a2, b2 = (run(program, typed, data) for program in programs)
    problems = differences(a2, b2)
    refused = False
    if a2:
        refused = a2.status == 1 and not a2.error
        if refused and a2.files != {DATA: data}:
            problems.append("A changed a data file that it refused")
        if data == saved and not a2.stdout.startswith(LOADED):
            problems.append("A did not load what it had saved")
    if problems:
        problems = ["after a new start from this data file:", repr(data), *problems]
    counts.update({"new starts from a data file": 1, "of them refused": refused})
    return Outcome(problems, [a.stdout, a2.stdout if a2 else b""], counts)


# ---------------------------------------------------------------- restart

BLUE, RESET = b"\x1b[34mMessage: ", b"\x1b[0m"
LOADED = BLUE + f"Loaded the data in {DATA}.".encode() + RESET + b"\n"
SAVED = BLUE + f"Your changes are saved in {DATA}.".encode() + RESET + b"\n"
EXIT = BLUE + b"Exit...\n" + RESET
TOP_MENU = re.compile(rb"^:: University Management System ::\n[^:]*: ", re.MULTILINE)
ENDS = "\n" + "".join(LINE_ENDS)
LINE = re.compile(rf"[^{ENDS}]*(?:\r\n|[{ENDS}])|[^{ENDS}]+\Z")
SAMPLE_GROUPS = {f"G{number:04}" for number in range(1, 5)}
SAMPLE_ENROLLED = {f"S{number:06}" for number in range(1, 5)}
SAMPLE_PROGRAMMES = {programme for programmes, _ in FACULTIES.values() for programme in programmes}
SAMPLE_COURSES = {f"{prefix}{n * 1111}" for _, prefix in FACULTIES.values() for n in range(1, 7)}


def held(data: bytes) -> dict[str, int]:
    """What a data file holds that the sample data does not."""
    rows: dict[str, list[list[str]]] = {}
    for line in data.decode().split("\n"):
        kind, *fields = line.split("\t")
        rows.setdefault(kind, []).append(fields)

    def column(kind: str, number: int) -> set[str]:
        return {row[number] for row in rows.get(kind, []) if len(row) > number} - {"\\-"}

    groups, programmes = column("group", 0), column("programme", 0)
    courses = column("course", 0)
    return {
        "closed registration": "closed" in column("registration", 0),
        "new registrants": TODAY in column("registrant", 3),
        "no registrants": "registrant" not in rows,
        "rejected registrants": "rejected" in rows,
        "new students": "S000013" in column("student", 0),
        "a blacklist": bool(column("blacklist", 0)),
        "removed students": bool(column("removed", 0)),
        "a waiting queue": bool(column("waiting", 0)),
        "two in a waiting queue": bool(column("waiting", 1)),
        "a representative": bool(column("group", 2)),
        "new groups": bool(groups - SAMPLE_GROUPS),
        "removed groups": bool(SAMPLE_GROUPS - groups),
        "new programmes": bool(programmes - SAMPLE_PROGRAMMES),
        "removed or renamed programmes": bool(SAMPLE_PROGRAMMES - programmes),
        "new courses": bool(courses - SAMPLE_COURSES),
        "removed or renamed courses": bool(SAMPLE_COURSES - courses),
        "materials": "material" in rows,
        "new enrolments": bool(column("enrolment", 0) - SAMPLE_ENROLLED),
        "past enrolments": "past-enrolment" in rows,
        "a tutor of a group's course": bool(column("group-course", 2)),
        "escaped characters": re.search(rb"\\[^-]", data) is not None,
    }


def menus_at(result: Result | None) -> list[int]:
    """Where each top menu begins in the output."""
    return [menu.start() for menu in TOP_MENU.finditer(result.stdout)] if result else []


def restart(program: list[str], menu_finder: list[str], seed: int) -> Outcome:
    """One session in one go, then in parts, each from the data file of the part before."""
    lines = LINE.findall(session(seed).decode())
    if lines[-1][-1] not in ENDS:
        lines[-1] += "\n"

    def typed(first: int, last: int, more: str = "") -> bytes:
        return ("".join(lines[first:last]) + more).encode()

    whole = run(program, typed(0, len(lines)))
    menus = menus_at(whole)
    menu = TOP_MENU.match(whole.stdout, menus[0]) if whole and menus else None
    if whole is None or menu is None:
        return Outcome(["it showed no top menu, or was still running after the last line"])
    printed, saved_in_one_go = without_saved(whole.stdout)

    # Pick some of the top menus, and find how many lines the program had read before each.
    r = random.Random(f"{seed} cuts")
    picks = sorted(r.sample(range(len(menus)), min(len(menus), r.choice([1, 1, 2, 3]))))
    known = {0: 1, len(lines): len(menus)}

    def menus_after(count: int) -> int:
        if count not in known:
            known[count] = len(menus_at(run(menu_finder, typed(0, count))))
        return known[count]

    cuts = [bisect.bisect_left(range(len(lines)), pick + 1, key=menus_after) for pick in picks]

    # Each part has to print what the whole session printed from one pick to the next.
    problems: list[str] = []
    counts: Counter[str] = Counter()
    data: bytes | None = None
    saved_in_parts = False
    for part, first in enumerate([0, *cuts]):
        begin = menus[picks[part - 1]] if part else 0
        wanted = printed[: menus[0]] if part else b""
        if part and data is not None:
            wanted = LOADED + wanted
            counts.update({"new starts from a data file": 1, **held(data)})
        names = ("wanted", f"part {part + 1}")
        if part < len(cuts):
            result = run(program, typed(first, cuts[part], "5\n"), data)
            wanted += printed[begin : menus[picks[part]]] + menu.group() + EXIT
        else:
            result = run(program, typed(first, len(lines)), data)
            wanted += printed[begin:]
        if result is None:
            problems = [f"{names[1]} was still running after {TIMEOUT} seconds"]
            break
        output, saved = without_saved(result.stdout)
        saved_in_parts |= saved
        problems = first_difference("stdout", wanted, output, names)
        if part < len(cuts):
            left = sorted(result.files)
            if result.status or result.error or left not in ([], [DATA]):
                problems.append(f"{names[1]}: {result.status}, {result.error!r}, files {left}")
        else:
            problems += differences(whole._replace(stdout=output), result._replace(stdout=output), names)
            if printed.endswith(EXIT) and saved_in_parts != saved_in_one_go:
                problems.append(f"said it saved, in one go: {saved_in_one_go}, in parts: {saved_in_parts}")
        if problems:
            break
        data = result.files.get(DATA)
    if problems:
        where = ", ".join(map(str, cuts))
        problems = [f"with a new start after line {where} of the input:", *problems]
    return Outcome(problems, [whole.stdout], counts)


def without_saved(stdout: bytes) -> tuple[bytes, bool]:
    """The output without the message at its end that the changes are saved, and if it was there."""
    return stdout.removesuffix(SAVED), stdout.endswith(SAVED)


# ---------------------------------------------------------------- the runs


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
    """The words of a command. Those that name a file or folder here are made absolute."""
    words = [argument] if Path(argument).is_file() else shlex.split(argument)
    if not words or shutil.which(words[0]) is None:
        raise argparse.ArgumentTypeError(f"cannot run {argument!r}")
    return [str(Path(word).resolve()) if Path(word).exists() else word for word in words]


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("programs", metavar="A B", type=command, nargs="+")
    option = parser.add_argument
    option("--restart", action="store_true", help="play each session of A in one go and in parts")
    option("--rules", action="store_true", help="check the rules in tools/rules.py too")
    option("--seconds", type=float, default=45, help="how long to go on (default: 45)")
    option("--seed", type=int, help="the first seed (default: random)")
    option("--jobs", type=int, default=os.cpu_count() or 1, help="default: one per core")
    option("--only", type=int, metavar="SEED", help="run this one, and write its input to stdout")
    option("--save", type=Path, metavar="FILE", help="with --only: write the input here instead")
    args = parser.parse_args()
    if len(args.programs) > 2 or (len(args.programs) < 2 and not args.restart):
        parser.error("give two programs, or with --restart one or two")
    if args.rules and args.restart:
        parser.error("--rules needs two programs, without --restart")
    if args.jobs < 1:
        parser.error("--jobs must be 1 or more")
    if args.save and args.only is None:
        parser.error("--save needs --only")

    def play_seed(seed: int) -> Outcome:
        if args.restart:
            return restart(args.programs[0], args.programs[-1], seed)
        return compare(args.programs, seed, args.rules)

    if args.only is not None:
        if args.save:
            args.save.write_bytes(session(args.only))
        else:
            sys.stdout.buffer.write(session(args.only))
            sys.stdout.flush()
        problems = play_seed(args.only).problems
        print(f"--- seed {args.only}", *problems or ["no problem"], sep="\n", file=sys.stderr)
        return 1 if problems else 0

    first = random.randrange(10**9) if args.seed is None else args.seed
    ran = failed = 0
    menus: set[str] = set()
    messages: set[str] = set()
    counts: Counter[str] = Counter()
    stop = time.monotonic() + args.seconds
    playing: deque[Future[Outcome]] = deque()
    with ThreadPoolExecutor(args.jobs) as pool:
        while failed < MAX_FAILURES:
            while len(playing) < 2 * args.jobs and (time.monotonic() < stop or not ran + len(playing)):
                playing.append(pool.submit(play_seed, first + ran + len(playing)))
            if not playing:
                break
            seed, outcome = first + ran, playing.popleft().result()
            ran += 1
            counts.update(outcome.counts)
            for stdout in outcome.shown:
                new_menus, new_messages = reached(stdout)
                menus |= new_menus
                messages |= new_messages
            if outcome.problems:
                failed += 1
                print(f"--- seed {seed}", *outcome.problems, sep="\n", flush=True)
        for future in playing:
            future.cancel()
    good = "give the same with new starts" if args.restart else "are the same"
    print(f"{ran - failed} of {ran} sessions {good}, from seed {first}")
    print(f"They reached {len(menus)} subsystem menus and {len(messages)} different messages")
    for name, count in counts.items():
        print(f"{count:6} {name}")
    never = [name for name, count in counts.items() if not count]
    if args.restart and ran >= 300 and (never or not counts):
        print("No session restarted with:", ", ".join(never) or "a data file")
        return 1
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
