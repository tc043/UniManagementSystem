#!/usr/bin/env python3
"""Say which rules of a university the data in a data file breaks.

    python3 tools/rules.py FILE...
    python3 tools/rules.py --reports PROGRAM FILE...   # its reports too
    python3 tools/rules.py --list

The ports are compared with the Java, so a bug in the Java is in all three and
no comparison sees it. These rules say what must be true of the data whatever the
programs do. This file reads the data on its own and takes nothing from them.

--reports starts PROGRAM (a binary or a quoted command line) with each file, asks
for all reports and compares their numbers with the file.

SAMPLE below lists the breaks that the sample data starts with, and OPEN the rules
that the programs do not keep yet. Neither makes this fail. --all shows them.
"""

import argparse
import math
import os
import re
import shlex
import subprocess
import sys
import tempfile
from collections import Counter
from collections.abc import Callable, Iterable, Iterator
from datetime import date, timedelta
from pathlib import Path
from typing import NamedTuple

DATA_FILE = "ums-data.txt"
TIMEOUT = 60

# ---------------------------------------------------------------- reading the file


class Person(NamedTuple):
    name: str
    email: str
    programme: str
    registered: date
    gender: str
    cgpa: float
    fee: float  # for the registration
    paid: bool
    due: date


class Student(NamedTuple):
    id: str
    person: Person
    admitted: date
    fee: float  # for the courses
    paid: bool
    due: date | None


class Group(NamedTuple):
    id: str
    capacity: int
    representative: str | None
    programme: str
    members: list[str]


class Course(NamedTuple):
    code: str
    name: str
    type: str
    price: float
    hours: int


class Programme(NamedTuple):
    id: str
    name: str
    groups: list[str]
    queue: list[str]


class Enrolment(NamedTuple):
    student: str
    course: str
    type: str
    price: float
    registered: date
    removed: date | None


class Tutor(NamedTuple):
    id: str
    name: str
    age: int
    gender: str
    level: str


class Faculty(NamedTuple):
    id: str
    name: str
    courses: list[Course]
    materials: list[str]
    programmes: list[Programme]
    links: list[tuple[str, str, str]]  # programme, course, type


class Data:
    """What is in a data file, in the order of its lines."""

    def __init__(self, text: str) -> None:
        self.lines = [line.split("\t") for line in text.split("\n")]
        self.at = 0
        self.one("university")
        self.last_numbers = dict(zip("STG", map(int, self.one("counters"))))
        self.one("registration")
        self.registrants = [person(f) for f in self.all("registrant")]
        self.rejected = [person(f) for f in self.all("rejected")]
        students = [
            Student(f[0], person(f[1:10]), day(f[10]), float(f[11]), f[12] == "yes", day_or_none(f[13]))
            for f in self.all("student")
        ]
        self.students = {student.id: student for student in students}
        self.on_roll = self.one("students")
        self.blacklist = self.one("blacklist")
        self.removed = self.one("removed")
        self.placed = self.one("waited")
        groups = [Group(f[0], int(f[1]), or_none(f[2]), f[3], f[4:]) for f in self.all("group")]
        self.groups = {group.id: group for group in groups}
        self.group_list = self.one("groups")
        self.faculties: list[Faculty] = []
        while self.kind() == "faculty":
            self.faculties.append(self.faculty())
        self.enrolments = [enrolment(f) for f in self.all("enrolment")]
        self.past = [enrolment(f) for f in self.all("past-enrolment")]
        self.tutors = [Tutor(f[0], f[1], int(f[2]), f[3], f[4]) for f in self.all("tutor")]
        self.tutor_courses = [(f[0], f[1], f[2]) for f in self.all("tutor-course")]
        self.group_courses = [(f[0], f[1], or_none(f[2])) for f in self.all("group-course")]
        self.group_tutors = [(f[0], f[1]) for f in self.all("group-tutor")]
        self.one("end")

    def kind(self) -> str:
        return self.lines[self.at][0]

    def one(self, kind: str) -> list[str]:
        """The fields of the next line, which must be of this kind."""
        if self.kind() != kind:
            raise ValueError(f"line {self.at + 1} is not of the kind {kind}")
        self.at += 1
        return [unescaped(field) for field in self.lines[self.at - 1][1:]]

    def all(self, kind: str) -> list[list[str]]:
        rows = []
        while self.kind() == kind:
            rows.append(self.one(kind))
        return rows

    def faculty(self) -> Faculty:
        id, name = self.one("faculty")
        courses = [Course(f[0], f[1], f[2], float(f[3]), int(f[4])) for f in self.all("course")]
        materials = [f[0] for f in self.all("material")]
        programmes = []
        while self.kind() == "programme":
            programmes.append(Programme(*self.one("programme"), self.one("programme-groups"), self.one("waiting")))
        links = [(f[0], f[1], f[2]) for f in self.all("link")]
        return Faculty(id, name, courses, materials, programmes, links)

    # What more than one rule asks for.

    @property
    def programmes(self) -> list[Programme]:
        return [programme for faculty in self.faculties for programme in faculty.programmes]

    @property
    def course_codes(self) -> list[str]:
        return [course.code for faculty in self.faculties for course in faculty.courses]

    def courses_of(self, student: str) -> list[Enrolment]:
        return [enrolment for enrolment in self.enrolments if enrolment.student == student]

    def people(self) -> list[tuple[str, Person]]:
        """Everyone but the tutors, with what to call them in a message."""
        waiting = [(person.name, person) for person in self.registrants + self.rejected]
        return waiting + [(student.id, student.person) for student in self.students.values()]


def person(f: list[str]) -> Person:
    return Person(f[0], f[1], f[2], day(f[3]), f[4], float(f[5]), float(f[6]), f[7] == "yes", day(f[8]))


def enrolment(f: list[str]) -> Enrolment:
    return Enrolment(f[0], f[1], f[2], float(f[3]), day(f[4]), day_or_none(f[5]))


NONE = "\\-"


def unescaped(field: str) -> str:
    if field == NONE:
        return field
    return re.sub(r"\\(.)", lambda escape: {"t": "\t", "n": "\n", "r": "\r"}.get(escape[1], escape[1]), field)


def or_none(field: str) -> str | None:
    return None if field == NONE else field


def day(field: str) -> date:
    return date.fromisoformat(field)


def day_or_none(field: str) -> date | None:
    return None if field == NONE else day(field)


# ---------------------------------------------------------------- the rules


class Break(NamedTuple):
    rule: str
    who: str  # what SAMPLE names
    text: str


Found = Iterator[tuple[str, str]]  # who, and the text
Check = Callable[[Data], Found]
RULES: dict[str, str] = {}
CHECKS: list[tuple[str, Check]] = []


def rule(name: str, words: str) -> Callable[[Check], Check]:
    def add(check: Check) -> Check:
        RULES[name] = words
        CHECKS.append((name, check))
        return check

    return add


def repeated(things: list) -> list:
    return [thing for thing, count in Counter(things).items() if count > 1]


def total_of(amounts: Iterable[float]) -> float:
    amounts = list(amounts)
    try:
        return math.fsum(amounts)
    except OverflowError:  # two prices of 1e308
        return sum(amounts)


def same_money(x: float, y: float) -> bool:
    return x == y or abs(x - y) < max(0.0051, 1e-9 * abs(y))


@rule("fee-is-the-sum", "The tuition fee is the sum of the prices of the courses the student is enrolled in.")
def fee_is_the_sum(data: Data) -> Found:
    for id in data.on_roll:
        fee, total = data.students[id].fee, total_of(e.price for e in data.courses_of(id))
        # A fee of 0.00000001 would count as a fee, so nothing has to be exactly nothing.
        if not same_money(fee, total) or (total == 0) != (fee == 0):
            yield id, f"{id} has a fee of {fee}, and courses for {total}"


@rule("money", "No price and no fee is below 0, or -0.0, or not a number.")
def money(data: Data) -> Found:
    amounts = [(s.id, "a fee", s.fee) for s in data.students.values()]
    amounts += [(c.code, "a price", c.price) for f in data.faculties for c in f.courses]
    amounts += [(e.student, f"a price for {e.course}", e.price) for e in data.enrolments + data.past]
    for who, what, amount in amounts:
        if not math.isfinite(amount) or math.copysign(1, amount) < 0:
            yield who, f"{who} has {what} of {amount}"


@rule("price", "A course has a price from 0 to 100000, and 1 credit hour or more.")
def price(data: Data) -> Found:
    for course in [course for faculty in data.faculties for course in faculty.courses]:
        if not 0 <= course.price <= 100_000 or course.hours < 1:
            yield course.code, f"{course.code} costs {course.price} and gives {course.hours} credit hours"


@rule("unpaid", "An unpaid tuition fee is above 0 and has a due date. Without a fee there is no due date.")
def unpaid(data: Data) -> Found:
    # A paid fee keeps its due date: the payment can be taken back.
    for student in data.students.values():
        if not student.paid and not (student.fee > 0 and student.due):
            yield student.id, f"{student.id} has not paid a fee of {student.fee}, due {student.due}"
        if student.paid and student.fee == 0 and student.due:
            yield student.id, f"{student.id} has no fee, and it is due {student.due}"


@rule("registration-due", "The registration fee is due 14 days after the registration.")
def registration_due(data: Data) -> Found:
    for who, person in data.people():
        if person.due != person.registered + timedelta(days=14):
            yield who, f"{who} registered on {person.registered}, and the fee is due {person.due}"


@rule("one-status", "A student is on the roll, on the blacklist or removed: one of the three.")
def one_status(data: Data) -> Found:
    lists = Counter(data.on_roll + data.blacklist + data.removed)
    for id in data.students:
        if lists[id] != 1:
            yield id, f"{id} is there {lists[id]} times"


@rule("gone", "A blacklisted or removed student has no group and no place in a queue, and a removed one no courses.")
def gone(data: Data) -> Found:
    for status, ids in (("blacklisted", data.blacklist), ("removed", data.removed)):
        for id in ids:
            has = [f"is in group {g.id}" for g in data.groups.values() if id in g.members]
            has += [f"represents group {g.id}" for g in data.groups.values() if id == g.representative]
            has += [f"waits for a group of {p.id}" for p in data.programmes if id in p.queue]
            has += ["has courses"] if status == "removed" and data.courses_of(id) else []
            if has:
                yield id, f"{id} is {status}, and {', '.join(has)}"


@rule("one-group", "A student is in one tutorial group at most, and there once.")
def one_group(data: Data) -> Found:
    for id in repeated([id for group in data.groups.values() for id in group.members]):
        groups = [group.id for group in data.groups.values() for member in group.members if member == id]
        yield id, f"{id} is in {', '.join(groups)}"


@rule("own-group", "A tutorial group and a queue hold students of its own programme.")
def own_group(data: Data) -> Found:
    places = [(id, f"in group {g.id} of", g.programme) for g in data.groups.values() for id in g.members]
    places += [(id, "in the queue of", p.id) for p in data.programmes for id in p.queue]
    for id, where, programme in places:
        chosen = data.students[id].person.programme
        if chosen != programme:
            yield id, f"{id} chose {chosen} and is {where} {programme}"


@rule("capacity", "A tutorial group has no more students than its capacity, which is 1 or more.")
def capacity(data: Data) -> Found:
    for group in data.groups.values():
        if group.capacity < max(1, len(group.members)):
            yield group.id, f"{group.id} has {len(group.members)} students and a capacity of {group.capacity}"


@rule("representative", "The representative of a tutorial group is in it.")
def representative(data: Data) -> Found:
    for group in data.groups.values():
        if group.representative and group.representative not in group.members:
            yield group.id, f"{group.representative} represents {group.id} and is not in it"


@rule("queue", "A student waits in one queue at most, not while in a group, and is marked as placed exactly then.")
def queue(data: Data) -> Found:
    waiting = [id for programme in data.programmes for id in programme.queue]
    members = {id for group in data.groups.values() for id in group.members}
    for id in repeated(waiting):
        yield id, f"{id} waits {waiting.count(id)} times"
    for id in sorted(members & set(waiting)):
        yield id, f"{id} waits and is in a group"
    for id in repeated(data.placed):
        yield id, f"{id} is marked as placed {data.placed.count(id)} times"
    for id in sorted((members | set(waiting)) ^ set(data.placed)):
        yield id, f"{id} is " + ("marked as placed, but has no place" if id in data.placed else "placed, and not marked")


@rule("enrolled-once", "No one is enrolled twice in one course.")
def enrolled_once(data: Data) -> Found:
    for id, code in repeated([(e.student, e.course) for e in data.enrolments]):
        yield id, f"{id} is enrolled in {code} more than once"


@rule("own-courses", "A student is enrolled in courses that exist, in the faculty of the student's programme.")
def own_courses(data: Data) -> Found:
    for e in data.enrolments:
        programme = data.students[e.student].person.programme
        faculty = next((f for f in data.faculties if programme in [p.id for p in f.programmes]), None)
        if e.course not in data.course_codes:
            yield e.student, f"{e.student} is enrolled in {e.course}, which does not exist"
        elif faculty and e.course not in [course.code for course in faculty.courses]:
            yield e.student, f"{e.student} ({programme}) is enrolled in {e.course} of another faculty"


@rule("enrolment-dates", "A dropped course has the day it was dropped, not before the enrolment. Others have none.")
def enrolment_dates(data: Data) -> Found:
    for e in data.enrolments:
        if e.removed:
            yield e.student, f"{e.student} still has {e.course}, dropped on {e.removed}"
    for e in data.past:
        if not e.removed or e.removed < e.registered:
            yield e.student, f"{e.student} took {e.course} on {e.registered} and dropped it on {e.removed}"


@rule("unique", "An ID or a code names one programme, course, tutor or group, and is not above the last one given out.")
def unique(data: Data) -> Found:
    tutors = [tutor.id for tutor in data.tutors]
    ids = [programme.id for programme in data.programmes] + tutors + data.course_codes + data.group_list
    for id in repeated(ids):
        yield id, f"there are {ids.count(id)} of {id}"
    for id in [*data.students, *data.groups, *tutors]:
        if not 1 <= int(id[1:]) <= data.last_numbers[id[0]]:
            yield id, f"{id} is there, and the last number is {data.last_numbers[id[0]]}"


@rule("programme-exists", "A student on the roll and a registrant have chosen a programme that exists.")
def programme_exists(data: Data) -> Found:
    ids = [programme.id for programme in data.programmes]
    people = [(id, data.students[id].person) for id in data.on_roll]
    for who, person in people + [(person.name, person) for person in data.registrants]:
        if person.programme not in ids:
            yield who, f"{who} chose {person.programme}, which does not exist"


@rule("group-exists", "Each tutorial group is in the list of the university and in that of its programme, once.")
def group_exists(data: Data) -> Found:
    for group in data.groups.values():
        lists = [programme.id for programme in data.programmes for id in programme.groups if id == group.id]
        if lists != [group.programme] or data.group_list.count(group.id) != 1:
            yield group.id, f"{group.id} is a group of {group.programme}, and in the lists of {lists or 'no programme'}"


@rule("links", "What names a programme, course, tutor or group names one that exists, and once.")
def links(data: Data) -> Found:
    tutors, courses = [tutor.id for tutor in data.tutors], data.course_codes
    taught = [(tutor, course) for tutor, course, _ in data.tutor_courses]
    for faculty in data.faculties:
        ids, codes = [p.id for p in faculty.programmes], [c.code for c in faculty.courses]
        for programme, course, _ in faculty.links:
            if programme not in ids or course not in codes:
                yield programme, f"{programme} has the course {course}, and one of them does not exist"
        for material in faculty.materials:
            if material.partition(":")[0] not in codes:
                yield material, f"there is {material}, and no such course"
        for thing in repeated([link[:2] for link in faculty.links]) + repeated(faculty.materials):
            yield str(thing), f"{thing} is there twice"
    for tutor, course, _ in data.tutor_courses:
        if tutor not in tutors or course not in courses:
            yield tutor, f"{tutor} teaches {course}, and one of them does not exist"
    for group, course, tutor in data.group_courses:
        if group not in data.groups or course not in courses:
            yield group, f"group {group} has the course {course}, and one of them does not exist"
        # No tutor yet is fine.
        if tutor and (tutor not in tutors or (tutor, course) not in taught):
            yield group, f"group {group} has {tutor} for {course}, who does not exist or does not teach it"
    for group, tutor in data.group_tutors:
        if group not in data.groups or tutor not in tutors:
            yield group, f"group {group} has the tutor {tutor}, and one of them does not exist"
    again = repeated(data.tutor_courses) + repeated([link[:2] for link in data.group_courses])
    for thing in again + repeated(data.group_tutors):
        yield thing[0], f"{thing} is there twice"


@rule("group-courses", "A tutorial group has courses of its own programme.")
def group_courses(data: Data) -> Found:
    offered = {(programme, course) for f in data.faculties for programme, course, _ in f.links}
    for id, course, _ in data.group_courses:
        # What does not exist is for the rule above.
        if id in data.groups and course in data.course_codes and (data.groups[id].programme, course) not in offered:
            yield id, f"{id} is a group of {data.groups[id].programme} and has the course {course}"


@rule("course-type", "A course has the same type in its programmes as in its faculty.")
def course_type(data: Data) -> Found:
    for faculty in data.faculties:
        types = {course.code: course.type for course in faculty.courses}
        for programme, course, type in faculty.links:
            if types.get(course, type) != type:
                yield course, f"{course} is {types[course]}, and {type} in {programme}"


@rule("names", "Names are not blank, and have no blanks around them.")
def names(data: Data) -> Found:
    named = [(who, person.name) for who, person in data.people()]
    named += [(thing.id, thing.name) for thing in data.tutors + data.programmes]
    named += [(course.code, course.name) for faculty in data.faculties for course in faculty.courses]
    blanks = "".join(map(chr, range(33)))  # what the programs take off, as Java's trim does
    for who, name in named:
        if not name or name != name.strip(blanks):
            yield who, f"{who} has the name {name!r}"


@rule("people", "A gender is M or F, a CGPA from 0.0 to 4.0, a tutor's age from 18 to 100, and a level a known one.")
def people(data: Data) -> Found:
    for who, person in data.people():
        if person.gender not in ("M", "F") or not 0 <= person.cgpa <= 4 or math.copysign(1, person.cgpa) < 0:
            yield who, f"{who} has the gender {person.gender} and a CGPA of {person.cgpa}"
    for t in data.tutors:
        if t.gender not in ("M", "F") or not 18 <= t.age <= 100 or t.level not in ("DEGREE", "MASTER", "DOCTORATE"):
            yield t.id, f"{t.id} is {t.gender}, {t.age}, {t.level}"


@rule("one-person", "No one is registered twice, with the same name and email address. A removed student can come back.")
def one_person(data: Data) -> Found:
    there = data.registrants + [s.person for s in data.students.values() if s.id not in data.removed]
    for name, email in repeated([(person.name.upper(), person.email.lower()) for person in there]):
        yield name, f"{name}, {email} is there more than once"


# ---------------------------------------------------------------- the reports

REPORTS = "reports"
RULES[REPORTS] = "The numbers in the reports are those of the data, for the students on the roll."
# From the top menu to every report and back. "_" is an empty line. It changes nothing.
ASK_FOR_REPORTS = """
    1 3 1 2 3 4
    2 5 _ 1 1 8 _ 9 2 4 4 _ 5 7 3 2 1 8 _ 9 2 4 4 _ 5 7 3 6
    3 3 1 _ 2 _ 3 4
    4 3 1 _ 2 _ 3 4
    5"""
NUMBER = r"(-?\d+(?:\.\d+)?)"


def from_reports(shown: str) -> dict[str, list[float]]:
    """The numbers in the output by name, such as "Total Tutors: 6" and "Number of Courses => 12"."""
    lines = {
        "{}": rf"(?:^[ |\-]*| {{4,}})(\S[^:=\n]*?) *(?::|=>) *\$?{NUMBER}(?=\D|$)",
        "Waiting for {}": rf"^Programme +(\w+) +{NUMBER}$",
        "Tutors of {}": rf"^-> (\w+), Tutors Assigned: {NUMBER}$",
        "Enrolled in {}": rf"^(\w+) +\| {NUMBER} +\| [^|\n]+\| [^|\n]+$",
        "Price of {}": rf"^(\w+) +\| \d+ +\| {NUMBER} *\| [^|\n]+$",
        "Subtotal of {}": rf"^(\w+) +\| \d+ +\| [^|\n]+\| {NUMBER} *$",
    }
    numbers: dict[str, list[float]] = {}
    for name, line in lines.items():
        for thing, number in re.findall(line, shown, re.MULTILINE):
            numbers.setdefault(name.format(thing), []).append(float(number))
    return numbers


def from_data(data: Data) -> dict[str, list[float]]:
    """What the reports should say, by the same names."""
    on_roll = [data.students[id] for id in data.on_roll]
    admitted = [student.person for student in on_roll]
    enrolments = [e for e in data.enrolments if e.student in data.on_roll]
    registered = len({e.student for e in enrolments})
    total = total_of(e.price for e in enrolments)
    paid = total_of(student.fee for student in on_roll if student.paid)
    # Older files can have blacklisted students in a group.
    on_roll_in = {id: sum(member in data.on_roll for member in group.members) for id, group in data.groups.items()}
    groups = [[data.groups[id] for id in programme.groups] for programme in data.programmes]
    every_group = [data.groups[id] for id in data.group_list]
    taught = {(tutor, course) for tutor, course, _ in data.tutor_courses}
    result: dict[str, list[float]] = {
        "Number of Admission": [len(admitted)],
        "Number of Rejection": [len(data.rejected)],
        "Male Admission": [sum(person.gender == "M" for person in admitted)],
        "Female Admission": [sum(person.gender == "F" for person in admitted)],
        "Male Rejection": [sum(person.gender == "M" for person in data.rejected)],
        "Female Rejection": [sum(person.gender == "F" for person in data.rejected)],
        "Total Registration Fee": [total_of(person.fee for person in admitted)],
        "Number of Courses": [len(data.course_codes)],
        "Number of Student": [len(on_roll)],
        "Number of Student Registered": [registered],
        "Number of Student No Registered": [len(on_roll) - registered],
        "Total": [total],
        "Total Tuition Fee": [total],
        "Average Tuition Fee per Student": [total / registered if registered else 0],
        # First in the roster report, then in the registration report.
        "Amount of Paid": [total_of(person.fee for person in admitted if person.paid), paid],
        "Amount of Unpaid": [total_of(person.fee for person in admitted if not person.paid), total - paid],
        # First in the overall report, then for each faculty.
        "Total number of programmes": [len(data.programmes), *(len(f.programmes) for f in data.faculties)],
        "Total number of courses": [len(data.course_codes)],
        "Total number of associations": [len(f.links) for f in data.faculties],
        "Number of courses associated with this programme": [
            sum(link[0] == programme.id for link in f.links) for f in data.faculties for programme in f.programmes
        ],
        "Total number of course materials assigned": [len(f.materials) for f in data.faculties],
        "Total Tutorial Groups": [len(every_group)],
        "Total Number of Tutorial Groups": [len(some) for some in groups],
        "Total Capacity of Tutorial Groups": [sum(g.capacity for g in some) for some in groups],
        "Total Number of Enrolled Students": [sum(on_roll_in[g.id] for g in some) for some in groups],
        "Total Number of All Tutorial Groups": [len(every_group)],
        "Total Capacity of All Tutorial Groups": [sum(g.capacity for g in every_group)],
        "Total Number of All Enrolled Students": [sum(on_roll_in[g.id] for g in every_group)],
        "Total Tutors": [len(data.tutors)],
        "Total Courses": [len({course for _, course in taught})],
        "Number of Courses Assigned": [sum(link[0] == tutor.id for link in taught) for tutor in data.tutors],
        "Number of Tutorial Groups Assigned": [
            sum(link[1] == tutor.id for link in data.group_tutors) for tutor in data.tutors
        ],
    }
    for programme in data.programmes:
        result[f"Waiting for {programme.id}"] = [len(programme.queue)]
    for code in {course for _, course in taught}:
        result[f"Tutors of {code}"] = [sum(link[1] == code for link in taught)]
    for code in {e.course for e in enrolments}:
        prices = [e.price for e in enrolments if e.course == code]
        result[f"Enrolled in {code}"] = [len(prices)]
        result[f"Subtotal of {code}"] = [total_of(prices)]
        result[f"Price of {code}"] = [course.price for f in data.faculties for course in f.courses if course.code == code][:1]
    return result


def breaks_in_reports(data: Data, shown: str) -> Iterator[Break]:
    said, right = from_reports(shown), from_data(data)
    for name in said:
        if re.match(r"(Waiting for|Tutors of|Enrolled in) ", name):
            right.setdefault(name, [])
    for name, numbers in right.items():
        found = said.get(name, [])
        if len(found) != len(numbers) or not all(map(same_money, found, numbers)):
            yield Break(REPORTS, name, f"{name}: the reports say {found}, and it is {numbers}")


def reports_of(program: list[str], saved: bytes) -> str:
    """What the program shows of this data in its reports."""
    typed = [line.replace("_", "") for line in ASK_FOR_REPORTS.split()]
    with tempfile.TemporaryDirectory(prefix="ums-rules-") as folder:
        file = Path(folder, DATA_FILE)
        file.write_bytes(saved)
        done = subprocess.run(
            program, input="\n".join(typed).encode(), capture_output=True, cwd=folder, timeout=TIMEOUT,
            env={**os.environ, "UMS_DATA": DATA_FILE},
        )  # fmt: skip
        if done.returncode or file.read_bytes() != saved:
            raise ValueError("asking for the reports stopped the program or changed the file")
    return done.stdout.decode("utf-8", errors="replace")


# ---------------------------------------------------------------- what is known

# What the sample data breaks. No session did that.
SAMPLE = {
    ("own-group", "S000003"),  # an REE student in G0002, a group of RSW
    ("own-courses", "S000003"),  # and enrolled in two courses of the other faculty
    ("links", "G0005"),  # T0005 is its tutor, and there is no G0005 until someone adds one
    ("group-courses", "G0001"),  # BAET4444 for a group of RDS
    ("group-courses", "G0002"),  # BAET4444 for a group of RSW
    ("group-courses", "G0003"),  # BACS6666 and BAET6666 for a group of REE
    ("group-courses", "G0004"),  # BACS2222 for a group of RME
    ("course-type", "BACS3333"),  # REPEAT, but ELECTIVE in RSW
    ("course-type", "BACS5555"),  # ELECTIVE, but REPEAT in RSW
    ("names", "BAET6666"),  # "ELECTRICAL TECHNOLOGY "
    ("one-person", "JOHNNY PANG"),  # S000010, and again in the queue
}
# Not kept yet. Fix the programs, then take the rule out of here. The group-courses
# are open because of the sample data: a merge gives its mistakes to the new group.
OPEN = {"group-courses"}


def in_sample(found: Break) -> bool:
    return (found.rule, found.who) in SAMPLE


def known(found: Break) -> bool:
    return found.rule in OPEN or in_sample(found)


def check(saved: bytes, program: list[str] | None = None) -> list[Break]:
    """Every break in a data file, and with a program those in its reports."""
    data = Data(saved.decode())
    breaks = [Break(name, who, text) for name, find in CHECKS for who, text in find(data)]
    if program:
        breaks += breaks_in_reports(data, reports_of(program, saved))
    return breaks


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("files", metavar="FILE", type=Path, nargs="*")
    parser.add_argument("--list", action="store_true", help="show the rules")
    parser.add_argument("--all", action="store_true", help="show the known breaks too")
    parser.add_argument("--reports", metavar="PROGRAM", type=shlex.split, help="check its reports too")
    args = parser.parse_args()
    if args.list:
        print(*(f"{name:<17}{words}{' (not kept yet)' * (name in OPEN)}" for name, words in RULES.items()), sep="\n")
        return 0
    if not args.files:
        parser.error("give a data file")
    program = args.reports and [str(Path(word).resolve()) if Path(word).exists() else word for word in args.reports]
    failed = False
    for file in args.files:
        try:
            found = check(file.read_bytes(), program)
        except (ValueError, IndexError, TypeError, KeyError) as problem:
            print(f"{file}: cannot check it: {problem}")
            failed = True
            continue
        for one in found:
            if args.all or not known(one):
                print(f"{file}: {one.rule}: {one.text}{' (known)' * known(one)}")
        failed |= any(not known(one) for one in found)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
