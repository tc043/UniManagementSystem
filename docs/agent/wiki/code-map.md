---
type: map
title: Code map
sources:
  - resource: ../../../src/
  - resource: ../../../rust/
  - resource: ../../../rattle/
generated:
  by: "claude-code"
  at: "2026-12-23T11:22:00+00:00"
verified: []
status: draft
---

# Code map

## Folders

| Path | What it is |
|---|---|
| [`src/`](../../../src/) | The Java, the oracle for the ports |
| [`rust/app/`](../../../rust/app/) | The Rust port: a library, `ums`, and a small console program that calls it |
| [`rust/tui/`](../../../rust/tui/README.md) | The full-screen interface over it |
| [`rust/app-cases/`](../../../rust/app-cases/) | Recorded sessions, for both ports. By hand: `.in`, `.today`, `.data`. **Recorded, never edit:** `.out`, `.exit`, `.saved` |
| [`rust/tools/`](../../../rust/tools/) | `record.py` records cases. `oracle/` makes the table of Java's numbers and text. `damaged_files.py`, `saving.py` and `big_file.py` compare builds |
| [`rattle/`](../../../rattle/README.md) | The Rattle port. `ums` has all the code, `app` is the program, `oracle` checks it against the table |
| [`rattle/tools/`](../../../rattle/tools/) | `build.sh`, `prove.sh` and the checks |
| [`rattle/PROVED`](../../../rattle/PROVED) | Which sources were proved last |
| [`tools/check.py`](../../../tools/check.py) | Runs every check, also [on GitHub](../../../.github/workflows/check.yml) |
| [`tools/rules.py`](../../../tools/rules.py) | The rules for the data and the reports, whatever the programs do. It reads a data file on its own |
| `build.xml`, `manifest.mf`, `nbproject/` | NetBeans project files for the Java |

## From Java to Rust

The Java has a `control` class for each feature and a `boundary` class, named `...UI`, for its prompts and tables. The Rust has one file for each subsystem, with both under the name of the control class.

| Java | `rust/app/src/` |
|---|---|
| `tester.Tester`, `control.UniSystem`, `boundary.UniSystemUI` | `lib.rs`, `run()` |
| `StudentRegistrationManagementSubsystem`, `StudentManagement`, `StudentCoursesManagement`, `StudentRegistrationManagementReport` | `srms.rs`; the last one is `Report`, and the two in the middle have a `...Ui` of their own |
| `ProgrammeCourseSubsystem`, `FacultyManagement`, `ProgrammeManagement`, `CourseManagement` | `pcs.rs` |
| `TutorialGroupManagementSubsystem`, `TutorialGroupAdministration`, `TutorialGroupStudentManagement`, `TutorialGroupManagementReport` | `tgms.rs` |
| `TeachingAssignmentSubsystem`, `TutorManagement`, `CourseTutorManagement`, `TeachingAssignmentReport` | `tas.rs` |
| `control.CodeReferences`: who and what has a programme or course, and what a rename or removal changes elsewhere | `code_references.rs` |
| `entity` | `entity.rs`, the same names. A `Student` holds its `Registrant` in `reg` |
| `entity.University`: all the data. `leavePlaces` takes a student out of the group and the queue, and `clearPlaces` does it for everyone not on the roll when a file is loaded | `university.rs` |
| `dao`: `SampleData` and the `...Initializer` classes | `dao.rs` |
| `dao`: `DataFile`, `DataReader`, `DataWriter` | `data_file.rs`, and `java/file.rs` for the disk |
| `adt` | `java/list.rs`: `DList` and `Queue` |
| `utility`: `UI`, `Menu`, `Input` | `ui.rs` |
| `utility.Dates`, `LocalDate` | `java/date.rs` |
| `System.in`, `System.out` | `java/io.rs` |
| Numbers, text, uncaught exceptions | `java/num.rs`, `java/text.rs`, `java/mod.rs` |
| Nothing: what a front end can offer and show | `choices.rs`, `records.rs` |

Most control methods keep their name, in snake case. If you can't find one, search for a message or title that it prints.

## From Rust to Rattle

`rattle/ums/src/` has a `.rt` file for each `.rs` file, with the same name, except:

- `java/mod.rs` is `java.rt`, `main.rs` is `rattle/app/src/main.rt`, and `java/oracle.rs` is `rattle/oracle/src/main.rt`.
- `records.rs` and the tests have none.
- `java/zone.rt`, the time zone, is new. The Rust uses `chrono`.
