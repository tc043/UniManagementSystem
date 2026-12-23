---
type: register
title: Subsystems, cases and words
sources:
  - resource: ../../../src/control/
  - resource: ../../../src/entity/University.java
  - resource: ../../../rust/app-cases/
generated:
  by: "claude-code"
  at: "2026-12-23T11:22:00+00:00"
verified: []
status: draft
---

# Subsystems, cases and words

| Menu | Subsystem | File in both ports | Cases |
|---|---|---|---|
| 1 | **SRMS**, Student Registration Management: registrants, students, blacklist, enrolments and fees | `srms` | `srms_*` |
| 2 | **PCS**, Programme and Course Management ("Course Management Subsystem" in the menu): programmes, courses and course materials of two faculties | `pcs` | `pcs_*` |
| 3 | **TGMS**, Tutorial Group Management: groups, representatives, waiting lists | `tgms` | `tgms_*` |
| 4 | **TAS**, Teaching Assignment: tutors, and which courses and groups they have | `tas` | `tas_*` |

Other cases: `main_*` and `smoke_eof` for the top menu and the end of input, `data_*` for the data file. Three go through several subsystems: `yes_and_no` (answers to a yes or no), `blank_names` and `unicode_digits_and_hex` (odd numbers). The cases that would catch a fixed bug are in [DECISIONS D-13](../../../rust/DECISIONS.md#d-13-bugs-are-fixed-in-all-programs).

To see all menus with their numbers, for a new `.in` file: `grep -n -A12 'Menu::of(' rust/app/src/*.rs`.

`entity.University` holds every list once. The subsystems share them, and the data file keeps them, with whether registration is open and the last student, tutor and group numbers.

## What goes along

- **A student is blacklisted**: the place in the tutorial group, also as representative, and in the waiting list. The courses and the fee stay. Back on the roll, the student can be queued again.
- **A blacklisted student is removed for good**: the courses go to the history. An unpaid fee stays, as a debt.
- **A course is removed**: its materials, and its links to programmes, tutors and tutorial groups.
- **A course is taken from a programme**: the programme's tutorial groups lose it too. Students keep it.
- **A tutorial group is removed**: its links to courses and tutors. Its students can be queued again. In a merge, the new group gets all of it.
- **A tutor is removed**: the links to courses and groups. The groups keep their courses.

A course can't be removed while a student on the roll or the blacklist takes it. Nor can a programme while such a student, a registrant in the queue or a tutorial group has it ([DECISIONS D-15](../../../rust/DECISIONS.md#d-15-a-change-reaches-everything-that-depends-on-it)).

**Limits:** a group's capacity is 1 to 1000 and a course's price 0 to 100,000. Up to 100 groups can be added at once.

## Words

- **Registrant**: an applicant. Once approved, the same person is a **student** with an ID. The others go to the rejected list.
- **Blacklist**: students taken out of the student list. They can go back, or to the **removed list** for good.
- **Course registration history**: the enrolments that were dropped.
- **Combined lists**: the courses and the programmes of both faculties together, for the other subsystems.
- **Course material**: a text such as `BACS1111:Lecture Notes`, in a list of the faculty.
- **Waiting list**: each programme's queue of students for its tutorial groups.
- **Waiting list history**: in spite of its name, the students who were put in a queue or a group and not taken out since. They are not offered for a queue again.
- **Slide**: a new screen, a line of 118 dashes.
