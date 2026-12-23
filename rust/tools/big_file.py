#!/usr/bin/env python3
"""See that the program stays fast when the university is big.

    python3 rust/tools/big_file.py A [B ..] [--students 25000]
    python3 rust/tools/big_file.py A [B ..] --each [--students 30000]
    python3 rust/tools/big_file.py --make FILE [--students 30000]

A and B are each a binary or a quoted command line, such as the Java program (see
damaged_files.py).

This makes a data file with so many students, and one with four times as many. A
session loads it, looks at everything and changes a bit of everything. Four times the
students may take 8 times the time. If one step goes through all students for each
student, that is 16 times. It is processor time, since a busy machine changes that
less. All programs must print the same and leave the same file.

--each times each thing that a user does, one session for each, as the best of three.
"""

import argparse
import filecmp
import os
import shlex
import shutil
import string
import subprocess
import sys
import tempfile
import time
from datetime import date, timedelta
from pathlib import Path
from typing import Iterable, NamedTuple

TODAY = date(2026, 12, 23)
DATA_FILE = "ums-data.txt"
TIMES_THE_STUDENTS = 4
TIMES_THE_TIME = 8
TIMEOUT = 300

# Two faculties: the programmes, and the courses as the code, the kind, the price and whether
# the faculty's programmes have it.
FACULTIES = {
    "FOCS": ("RDS RSW", "BACS1111 MAIN 777.0,BACS2222 ELECTIVE 777.0,BACS3333 MAIN 1080.0"),
    "FOET": ("REE RME", "BAET1111 MAIN 888.0,BAET2222 ELECTIVE 540.0"),
}
FACULTY_OF = {p: name for name, (programmes, _) in FACULTIES.items() for p in programmes.split()}
# Half of the students are in the first one.
PROGRAMMES = ("RDS", "RSW", "RDS", "REE", "RDS", "RME")
MEMBERS = 20



class Action(NamedTuple):
    way_in: str  # from the top menu to the one where it is done
    typed: str  # "_" is a space
    way_out: str


# What a user does. Actions in the same menu are together, so that a session of all of them
# shows few menus.
ACTIONS = {
    "load the file and leave": Action("", "", ""),
    "add a student": Action("1 1 1", "3 NEW_ONE a@b.com RDS M 4 y y", "6 4 4"),
    "list the students, five ways": Action("1 1 2", "1 1 2 3 4 5 x", "3 4 4"),
    "rename a student": Action("1 1 2", "2 S000007 1 1 ANOTHER_NAME y", "3 4 4"),
    "put a student on the blacklist": Action("1 1 3", "2 S000008 y 1 _", "5 4 4"),
    "apply for courses": Action("1 2", "1 S000005 1 BAET2222 y", "6 4"),
    "remove a student's course": Action("1 2", "2 S000014 BACS2222 y", "6 4"),
    "search a student's courses": Action("1 2", "3 S000006 _", "6 4"),
    "list students by course": Action("1 2", "4 RDS RSW RDS 0 0 0 x BACS1111,BACS3333", "6 4"),
    "list the past enrolments": Action("1 2", "5 _", "6 4"),
    "the reports on students": Action("1 3", "1 2", "3 4"),
    "rename a programme": Action("2 1 1", "3 RSW XSW NEW_NAME yes", "9 3 6"),
    "rename a course": Action("2 2 2", "3 BAET1111 BAET9999 NEW_NAME MAIN 100 3 yes", "7 3 6"),
    "remove a programme": Action("2 2 1", "2 REE yes", "9 3 6"),
    "make two groups": Action("3 1 1", "1 RDS 2 y", "5 4 4"),
    "merge two groups": Action("3 1 1", "3 RDS G0001 G0002 50 y", "5 4 4"),
    "remove a group": Action("3 1 1", "2 RDS G0005 y", "5 4 4"),
    "list the groups": Action("3 1 3", "1 _ 2 RDS _", "x 4 4"),
    "add a waiting student to a group": Action("3 2", "1 RDS G0004 y n", "7 4"),
    "remove a student from a group": Action("3 2", "2 RDS G0004 S000212 y", "7 4"),
    "change a student's group": Action("3 2", "3 RDS G0004 S000214 G0007 y", "7 4"),
    "search a student in a group": Action("3 2", "5 RDS G0004 S000216 _", "7 4"),
    "queue a student": Action("3 2 6", "1 RDS y n 2 RDS", "3 7 4"),
    "the reports on groups": Action("3 3", "1 _ 2 _", "3 4"),
    "list the tutors' groups": Action("4 1", "2", "5 4"),
    "the reports on tutors": Action("4 3", "1 _ 2 _", "3 4"),
}


def session(actions: Iterable[Action]) -> str:
    """What to type for the actions, and to leave."""
    words: list[str] = []
    at: list[str] = []
    back: list[str] = []
    for way_in, typed, way_out in [*actions, Action("", "5", "")]:
        way = way_in.split()
        shared = len(os.path.commonprefix([at, way]))
        words += back[: len(at) - shared] + way[shared:] + typed.split()
        at, back = way, way_out.split()
    return "".join(word.replace("_", " ").strip() + "\n" for word in words)


def letters(number: int) -> str:
    """The number in letters: names have no digits."""
    word = ""
    while True:
        number, last = divmod(number, 26)
        word = string.ascii_uppercase[last] + word
        if not number:
            return word


def data(students: int) -> str:
    """A data file with so many students. It has a bit of everything, most of it in proportion."""
    person_lines: dict[str, list[str]] = {"listed": [], "blacklisted": [], "removed": []}
    ids: dict[str, list[str]] = {state: [] for state in person_lines}
    waited: list[str] = []
    seated: dict[str, list[str]] = {programme: [] for programme in FACULTY_OF}
    waiting: dict[str, list[str]] = {programme: [] for programme in FACULTY_OF}
    enrolments: list[str] = []
    past: list[str] = []

    def person(i: int, name: str, programme: str) -> str:
        registered = date(2024, 1, 1) + timedelta(days=i * 7919 % 1000)
        due = registered + timedelta(days=14)
        fields = [name, f"{name.replace(' ', '.').lower()}@example.com", programme, registered,
                  "MF"[i % 2], (i % 21) / 10 + 2, 60.0, "no" if i % 4 == 0 else "yes", due]  # fmt: skip
        return "\t".join(map(str, fields))

    for i in range(1, students + 1):
        student = f"S{i:06d}"
        programme = PROGRAMMES[i % len(PROGRAMMES)]
        courses = [course.split(" ") for course in FACULTIES[FACULTY_OF[programme]][1].split(",")]
        state = {48: "blacklisted", 49: "removed"}.get(i % 50, "listed")
        # The first ones have no courses, for those who apply.
        is_enrolled = state == "listed" and i > 5 and i % 10
        price = 0.0
        for code, kind, cost in courses if is_enrolled else []:
            price += float(cost)
            enrolments.append(f"enrolment\t{student}\t{code}\t{kind.lower()}\t{cost}\t2026-01-01\t\\-")
        if i % 20 == 0:
            past.append(f"past-enrolment\t{student}\tBACS1111\tmain\t777.0\t2025-01-01\t2025-02-01")
        fee = f"{price}\tno\t2026-01-15" if is_enrolled and i % 3 else f"{price}\tyes\t\\-"
        name = f"STUDENT {letters(i)}"
        line = f"student\t{student}\t{person(i, name, programme)}\t2024-10-01\t{fee}"
        person_lines[state].append(line)
        ids[state].append(student)
        if state == "listed" and i > 60 and i % 10 < 9:
            waited.append(student)
            (seated if i % 10 < 7 else waiting)[programme].append(student)

    groups: dict[str, list[str]] = {programme: [] for programme in FACULTY_OF}
    group_lines = []
    seats = [(p, seated[p][at : at + MEMBERS]) for p in FACULTY_OF for at in range(0, len(seated[p]), MEMBERS)]
    for number, (programme, members) in enumerate(seats, 1):
        group = f"G{number:04d}"
        groups[programme].append(group)
        group_lines.append("\t".join(["group", group, "24", members[0], programme, *members]))
    all_groups = [group for programme in FACULTY_OF for group in groups[programme]]
    tutors = [f"T{number:04d}" for number in range(1, students // 1000 + 7)]

    lines = ["university\t1", f"counters\t{students}\t{len(tutors)}\t{len(all_groups)}", "registration\topen"]
    for kind, count in (("registrant", students // 100), ("rejected", students // 50)):
        lines += [f"{kind}\t{person(i, f'NEW {letters(i)}', PROGRAMMES[i % 6])}" for i in range(count)]
    lines += [line for of_state in person_lines.values() for line in of_state]
    lines += ["\t".join(["students", *ids["listed"]]), "\t".join(["blacklist", *ids["blacklisted"]])]
    lines += ["\t".join(["removed", *ids["removed"]]), "\t".join(["waited", *waited])]
    lines += [*group_lines, "\t".join(["groups", *all_groups])]
    for faculty, (programmes, courses) in FACULTIES.items():
        lines.append(f"faculty\t{faculty}\tFACULTY {faculty}")
        split = [course.split(" ") for course in courses.split(",")]
        lines += [f"course\t{code}\tCOURSE {code}\t{kind}\t{price}\t3" for code, kind, price in split]
        lines.append(f"material\t{split[0][0]}:Lecture Notes")
        for programme in programmes.split():
            lines += [f"programme\t{programme}\tPROGRAMME {programme}"]
            lines += ["\t".join(["programme-groups", *groups[programme]])]
            lines += ["\t".join(["waiting", *waiting[programme]])]
        lines += [f"link\t{p}\t{code}\t{kind}" for p in programmes.split() for code, kind, _ in split]
    lines += enrolments + past
    lines += [f"tutor\t{tutor}\tTUTOR {tutor}\t{30 + i % 30}\t{'MF'[i % 2]}\tMASTER" for i, tutor in enumerate(tutors)]
    lines += [f"tutor-course\t{tutor}\tBACS1111\tLECTURE" for tutor in tutors]
    pairs = [(group, tutors[i % len(tutors)]) for i, group in enumerate(all_groups)]
    lines += [f"group-course\t{group}\tBACS1111\t{tutor}" for group, tutor in pairs]
    lines += [f"group-tutor\t{group}\t{tutor}" for group, tutor in pairs]
    return "\n".join([*lines, "end", ""])


class Result(NamedTuple):
    processor: float  # seconds
    wall: float
    folder: Path  # with what it printed, and its data file


def run(command: list[str], file: Path, typed: str, folder: Path) -> Result:
    # Java says on stderr that it picked the last two up.
    left_out = ("UMS_DATA", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")
    env = {k: v for k, v in os.environ.items() if k not in left_out} | {"UMS_TODAY": str(TODAY)}
    folder.mkdir()
    shutil.copy(file, folder / DATA_FILE)
    (folder / "input").write_text(typed)
    begun, before = time.monotonic(), os.times()
    with open(folder / "input", "rb") as stdin, open(folder / "stdout", "wb") as stdout:
        try:
            done = subprocess.run(command, stdin=stdin, stdout=stdout, stderr=subprocess.PIPE, cwd=folder,
                                  env=env, timeout=TIMEOUT)  # fmt: skip
        except subprocess.TimeoutExpired:
            sys.exit(f"{command[0]} takes over {TIMEOUT} seconds. --each shows what takes long.")
    after, wall = os.times(), time.monotonic() - begun
    if done.returncode or done.stderr:
        sys.exit(f"{command[0]} ended with {done.returncode}: {done.stderr.decode(errors='replace')[:500]}")
    printed = (folder / "stdout").read_bytes()
    if b"Loaded the data in" not in printed[:200] or b"End of input" in printed[-200:]:
        sys.exit(f"{command[0]} did not load the file, or was not done at the end of the input")
    processor = after.children_user - before.children_user + after.children_system - before.children_system
    return Result(processor, wall, folder)


def same(results: list[Result]) -> None:
    for result in results[1:]:
        for name in ("stdout", DATA_FILE):
            a, b = results[0].folder / name, result.folder / name
            if not filecmp.cmp(a, b, shallow=False):
                xs, ys = a.read_bytes().split(b"\n"), b.read_bytes().split(b"\n")
                at = next((i for i, (x, y) in enumerate(zip(xs, ys)) if x != y), min(len(xs), len(ys)))
                shown = [lines[at][:200] if at < len(lines) else None for lines in (xs, ys)]
                sys.exit(f"{name} differs in line {at + 1}: {shown[0]!r} and {shown[1]!r}")


def check_growth(commands: list[list[str]], students: int, folder: Path) -> None:
    typed = session(ACTIONS.values())
    files = [folder / "small.txt", folder / "large.txt"]
    files[0].write_text(data(students))
    files[1].write_text(data(students * TIMES_THE_STUDENTS))
    results = []
    for number, command in enumerate(commands):
        small, large = (run(command, file, typed, folder / f"{number}-{file.stem}") for file in files)
        results.append((small, large))
        print(f"{command[0]}: {small.processor:.1f} s for {students} students, "
              f"{large.processor:.1f} s for {students * TIMES_THE_STUDENTS}")  # fmt: skip
        if large.processor > small.processor * TIMES_THE_TIME:
            sys.exit(f"That is over {TIMES_THE_TIME} times as long for {TIMES_THE_STUDENTS} times the students. "
                     "--each shows what takes long.")  # fmt: skip
    for of_size in zip(*results):
        same(list(of_size))


def time_each(commands: list[list[str]], students: int, folder: Path) -> None:
    file = folder / "data.txt"
    file.write_text(data(students))
    print(f"{students} students; seconds, with loading")
    for name, action in ACTIONS.items():
        results = []
        for number, command in enumerate(commands):
            tries = [run(command, file, session([action]), folder / f"{number}-{attempt}") for attempt in range(3)]
            results.append(min(tries, key=lambda result: result.wall))
        same(results)
        print(f"{name:<34}" + "".join(f"{result.wall:8.2f}" for result in results), flush=True)
        for number, _ in enumerate(commands):
            for attempt in range(3):
                shutil.rmtree(folder / f"{number}-{attempt}")


def command(text: str) -> list[str]:
    words = shlex.split(text)
    found = shutil.which(words[0])
    if found is None:
        sys.exit(f"cannot run {words[0]}")
    return [os.path.abspath(found), *words[1:]]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("programs", metavar="PROGRAM", nargs="*")
    parser.add_argument("--students", type=int, help="default: 25000, or 30000 with --each and --make")
    parser.add_argument("--each", action="store_true", help="time each action")
    parser.add_argument("--make", type=Path, metavar="FILE", help="only write a data file")
    args = parser.parse_args()
    if args.make:
        args.make.write_text(data(args.students or 30_000))
        return
    if not args.programs:
        parser.error("no program")
    commands = [command(program) for program in args.programs]
    with tempfile.TemporaryDirectory(prefix="ums-big-") as folder:
        if args.each:
            time_each(commands, args.students or 30_000, Path(folder))
        else:
            check_growth(commands, args.students or 25_000, Path(folder))


if __name__ == "__main__":
    main()
