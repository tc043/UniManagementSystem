#!/usr/bin/env python3
"""See that the program stays fast when the university is big.

    python3 rust/tools/big_file.py A [B ..] [--students 40000]
    python3 rust/tools/big_file.py --make FILE [--students 40000]

A and B are each a binary or a quoted command line, such as the Java program (see
damaged_files.py). Needs Linux.

This makes a data file with so many students, and one with a quarter of them. In one
session with each, a user looks at everything and changes a bit of everything. Four
times the students may take 10 times the time, for each action. If something goes
through all students for each student, that is nearer to 16 times. It is processor
time, which changes less on a busy machine, and what takes too long is tried again.
All programs must print the same and leave the same file. --make only writes the
data file.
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
import threading
from datetime import date, timedelta
from pathlib import Path
from typing import Iterator, NamedTuple

TODAY = date(2026, 12, 23)
DATA_FILE = "ums-data.txt"
NOT_A_NUMBER = b"Invalid input, please enter a number."
TIMES_THE_STUDENTS = 4
TIMES_THE_TIME = 10
# Less than this is taken for this, in seconds: the clock ticks 100 times in a second.
SHORT = 0.15
TIMEOUT = 120  # seconds for a session

# Two faculties: the programmes, and the courses that all of them have, as the code, the kind
# and the price. The second faculty also has a programme and a course that no one takes.
FACULTIES = {
    "FOCS": ("RDS RSW", "BACS1111 MAIN 777.0,BACS2222 ELECTIVE 777.0,BACS3333 MAIN 1080.0"),
    "FOET": ("REE RME", "BAET1111 MAIN 888.0,BAET2222 ELECTIVE 540.0"),
}
FACULTY_OF = {p: name for name, (programmes, _) in FACULTIES.items() for p in programmes.split()}
# Half of the students are in the first one.
PROGRAMMES = ("RDS", "RSW", "RDS", "REE", "RDS", "RME")
NOT_TAKEN = ["programme\tRXX\tPROGRAMME RXX", "programme-groups", "waiting"]
MEMBERS = 20



class Action(NamedTuple):
    way_in: str  # from the top menu to the one where it is done
    typed: str  # "_" is a space
    way_out: str


# What a user does, in one session: few menus lie between two of these.
ACTIONS = {
    "load the file": Action("", "", ""),
    "add a student": Action("1 1 1", "3 NEW_ONE a@b.com RDS M 4 y y", "6 4 4"),
    "approve a registrant": Action("1 1 1", "2 y n", "6 4 4"),
    "list the students, five ways": Action("1 1 2", "1 1 2 3 4 5 x", "3 4 4"),
    "rename a student": Action("1 1 2", "2 S000007 1 1 ANOTHER_NAME y", "3 4 4"),
    "put a student on the blacklist": Action("1 1 3", "2 S000008 y 1 _", "5 4 4"),
    "remove a student for good": Action("1 1 3", "4 S000048 y", "5 4 4"),
    "apply for courses": Action("1 2", "1 S000005 1 BAET2222 y", "6 4"),
    "remove a student's course": Action("1 2", "2 S000014 BACS2222 y", "6 4"),
    "search a student's courses": Action("1 2", "3 S000006 _", "6 4"),
    "list students by course": Action("1 2", "4 RDS RSW RDS 0 0 0 x BACS1111,BACS3333", "6 4"),
    "list the past enrolments": Action("1 2", "5 _", "6 4"),
    "the reports on students": Action("1 3", "1 2", "3 4"),
    "rename a programme": Action("2 1 1", "3 RSW XSW NEW_NAME yes", "9 3 6"),
    "rename a course": Action("2 2 2", "3 BAET1111 BAET9999 NEW_NAME MAIN 100 3 yes", "7 3 6"),
    "try to remove a course": Action("2 2 2", "2 BAET2222", "7 3 6"),
    "remove a course": Action("2 2 2", "2 BAET3333 y", "7 3 6"),
    "try to remove a programme": Action("2 2 1", "2 REE", "9 3 6"),
    "remove a programme": Action("2 2 1", "2 RXX y", "9 3 6"),
    "make two groups": Action("3 1 1", "1 RDS 2 y", "5 4 4"),
    "merge two groups": Action("3 1 1", "3 RDS G0001 G0002 50 y", "5 4 4"),
    "remove a group": Action("3 1 1", "2 RDS G0005 y", "5 4 4"),
    "list the groups": Action("3 1", "3 1 _ 2 RDS _ x", "4 4"),
    "add a waiting student to a group": Action("3 2", "1 RDS G0004 y n", "7 4"),
    "remove a student from a group": Action("3 2", "2 RDS G0004 S000212 y", "7 4"),
    "change a student's group": Action("3 2", "3 RDS G0004 S000214 G0007 y", "7 4"),
    "search a student in a group": Action("3 2", "5 RDS G0004 S000216 _", "7 4"),
    "queue a student": Action("3 2 6", "1 RDS y n 2 RDS", "3 7 4"),
    "the reports on groups": Action("3 3", "1 _ 2 _", "3 4"),
    "list the tutors' groups": Action("4 1", "2", "7 4"),
    "remove a tutor": Action("4 1", "6 T0002 y", "7 4"),
    "the reports on tutors": Action("4 3", "1 _ 2 _", "3 4"),
}


def steps() -> Iterator[tuple[str, str]]:
    """Each action, with what to type for it: from the menu of the last one to its own."""
    at: list[str] = []
    back: list[str] = []
    for name, (way_in, typed, way_out) in ACTIONS.items():
        way = way_in.split()
        shared = len(os.path.commonprefix([at, way]))
        words = [*back[: len(at) - shared], *way[shared:], *typed.split()]
        yield name, "".join(word.replace("_", " ").strip() + "\n" for word in words)
        at, back = way, way_out.split()
    yield "leave", "".join(f"{word}\n" for word in [*back, "5"])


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
        if faculty == "FOET":
            lines.append("course\tBAET3333\tCOURSE BAET3333\tELECTIVE\t100.0\t3")
        lines.append(f"material\t{split[0][0]}:Lecture Notes")
        for programme in programmes.split():
            lines += [f"programme\t{programme}\tPROGRAMME {programme}"]
            lines += ["\t".join(["programme-groups", *groups[programme]])]
            lines += ["\t".join(["waiting", *waiting[programme]])]
        if faculty == "FOET":
            lines += NOT_TAKEN
        lines += [f"link\t{p}\t{code}\t{kind}" for p in programmes.split() for code, kind, _ in split]
    lines += enrolments + past
    lines += [f"tutor\t{tutor}\tTUTOR {tutor}\t{30 + i % 30}\t{'MF'[i % 2]}\tMASTER" for i, tutor in enumerate(tutors)]
    lines += [f"tutor-course\t{tutor}\tBACS1111\tLECTURE" for tutor in tutors]
    pairs = [(group, tutors[i % len(tutors)]) for i, group in enumerate(all_groups)]
    lines += [f"group-course\t{group}\tBACS1111\t{tutor}" for group, tutor in pairs]
    lines += [f"group-tutor\t{group}\t{tutor}" for group, tutor in pairs]
    return "\n".join([*lines, "end", ""])


class Result(NamedTuple):
    seconds: dict[str, float]  # of processor time, for each action
    folder: Path  # with what it printed, and its data file


def processor_time(process: subprocess.Popen) -> float:
    fields = Path(f"/proc/{process.pid}/stat").read_text().rpartition(")")[2].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def run(command: list[str], file: Path, folder: Path) -> Result:
    # Java says on stderr that it picked the last two up.
    left_out = ("UMS_DATA", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")
    env = {k: v for k, v in os.environ.items() if k not in left_out} | {"UMS_TODAY": str(TODAY)}
    folder.mkdir()
    shutil.copy(file, folder / DATA_FILE)
    seconds: dict[str, float] = {}
    printed = bytearray()
    before = 0.0
    with open(folder / "stderr", "wb") as stderr:
        process = subprocess.Popen(command, cwd=folder, env=env, stdin=subprocess.PIPE,
                                   stdout=subprocess.PIPE, stderr=stderr)  # fmt: skip
    timer = threading.Timer(TIMEOUT, process.kill)
    timer.start()
    for name, typed in steps():
        # A menu says that this is not a number. Then the action is done.
        end = b"" if name == "leave" else NOT_A_NUMBER
        begin = len(printed)
        process.stdin.write(typed.encode() + (b"?\n" if end else b""))
        process.stdin.flush()
        while chunk := process.stdout.read1():
            printed += chunk
            if end and end in printed[max(begin, len(printed) - len(chunk) - len(end)) :]:
                break
        else:
            break
        seconds[name] = processor_time(process) - before
        before += seconds[name]
    status = process.wait()
    in_time = timer.is_alive()
    timer.cancel()
    (folder / "stdout").write_bytes(printed)
    if not in_time:
        sys.exit(f"{command[0]} takes over {TIMEOUT} seconds. It was at: {name}")
    problem = (folder / "stderr").read_text(errors="replace")[:500]
    if status or problem or name != "leave" or b"Loaded the data in" not in printed[:200]:
        sys.exit(f"{command[0]} ended with {status}, at: {name}\n{problem}")
    return Result(seconds, folder)


def same(results: list[Result]) -> None:
    for result in results[1:]:
        for name in ("stdout", DATA_FILE):
            a, b = results[0].folder / name, result.folder / name
            if not filecmp.cmp(a, b, shallow=False):
                xs, ys = a.read_bytes().split(b"\n"), b.read_bytes().split(b"\n")
                at = next((i for i, (x, y) in enumerate(zip(xs, ys)) if x != y), min(len(xs), len(ys)))
                shown = [lines[at][:200] if at < len(lines) else None for lines in (xs, ys)]
                sys.exit(f"{name} differs in line {at + 1}: {shown[0]!r} and {shown[1]!r}")


def check(commands: list[list[str]], students: int, folder: Path) -> list[str]:
    """Shows the times, and gives what takes too long."""
    folder.mkdir()
    sizes = (students // TIMES_THE_STUDENTS, students)
    results: list[list[Result]] = []
    for size in sizes:
        file = folder / f"{size}.txt"
        file.write_text(data(size))
        results.append([run(c, file, folder / f"{size}-{n}") for n, c in enumerate(commands)])
        same(results[-1])
    print(f"Seconds for {sizes[0]} and {sizes[1]} students" + (", for each program" if commands[1:] else ""))
    problems = []
    for name in ACTIONS:
        line = f"{name:<34}"
        for command, small, large in zip(commands, *results):
            line += f"{small.seconds[name]:8.2f}{large.seconds[name]:8.2f}"
            if large.seconds[name] > max(small.seconds[name], SHORT) * TIMES_THE_TIME:
                problems.append(f"{command[0]}: {name}")
        print(line)
    return problems


def command(text: str) -> list[str]:
    words = shlex.split(text)
    found = shutil.which(words[0])
    if found is None:
        sys.exit(f"cannot run {words[0]}")
    return [os.path.abspath(found), *words[1:]]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("programs", metavar="PROGRAM", nargs="*")
    parser.add_argument("--students", type=int, default=40_000)
    parser.add_argument("--make", type=Path, metavar="FILE", help="only write a data file")
    args = parser.parse_args()
    if args.make:
        args.make.write_text(data(args.students))
        return
    if not args.programs:
        parser.error("no program")
    if not sys.platform.startswith("linux"):
        sys.exit("needs Linux")
    commands = [command(program) for program in args.programs]
    with tempfile.TemporaryDirectory(prefix="ums-big-") as folder:
        problems = check(commands, args.students, Path(folder) / "first")
        if problems:
            again = check(commands, args.students, Path(folder) / "second")
            problems = [problem for problem in problems if problem in again]
    if problems:
        limit = f"{TIMES_THE_TIME} times as long for {TIMES_THE_STUDENTS} times the students"
        sys.exit("\n".join([f"These take over {limit}:", *problems]))
    print(f"{len(ACTIONS)} actions, and none is much slower for {args.students} students")


if __name__ == "__main__":
    main()
