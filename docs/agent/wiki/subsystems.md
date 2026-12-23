---
type: register
title: Subsystems, cases and words
sources:
  - resource: ../../../src/control/
  - resource: ../../../src/entity/University.java
  - resource: ../../../rust/app-cases/
generated:
  by: "claude-code"
  at: "2026-12-23T10:15:00+00:00"
verified: []
status: draft
---

# Subsystems, cases and words

| Menu | Subsystem | File in both ports | Cases |
|---|---|---|---|
| 1 | **SRMS**, Student Registration Management: registrants, students, blacklist, enrolments and fees | `srms` | `srms_*` |
| 2 | **PCS**, Programme and Course Management ("Course Management Subsystem" in the menu): programmes, courses and course materials of two faculties | `pcs` | `pcs_*` |
| 3 | **TGMS**, Tutorial Group Management: groups, representatives, waiting lists | `tgms` | `tgms_*` |
| 4 | **TAS**, Teaching Assignment: which tutor has which courses and groups | `tas` | `tas_*` |

Other cases: `main_*` and `smoke_eof` for the top menu and the end of input, `data_*` for the data file, and `unicode_digits_and_hex`, which goes through several subsystems with odd numbers. The cases that would catch a fixed bug are in [DECISIONS D-13](../../../rust/DECISIONS.md#d-13-bugs-are-fixed-in-all-programs).

To see all menus with their numbers, for a new `.in` file: `grep -n -A12 'Menu::of(' rust/app/src/*.rs`.

`entity.University` holds every list once. The subsystems share them, and the data file keeps them, with whether registration is open and the last student, tutor and group numbers.

## Words

- **Registrant**: an applicant. Once approved, the same person is a **student** with an ID. The others go to the rejected list.
- **Blacklist**: students taken out of the student list. They can go back, or to the **removed list** for good.
- **Course registration history**: the enrolments that were removed.
- **Combined lists**: the courses and the programmes of both faculties together, for the other subsystems ([D-15](../../../rust/DECISIONS.md#d-15-pcs-changes-reach-the-other-subsystems)).
- **Course material**: a text such as `BACS1111:Lecture Notes`, in a list of the faculty.
- **Waiting list**: each programme's queue of students for its tutorial groups.
- **Waiting list history**: in spite of its name, the students who were put in a queue or a group and not taken out since. They are not offered for a queue again.
- **Slide**: a new screen, a line of 118 dashes.
