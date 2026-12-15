---
type: register
title: Subsystems, coverage and kept bugs
description: The four subsystems of the University Management System, their menus, the lists they share, the recorded cases that cover each one, and the Java bugs the Rust port reproduces on purpose.
sources:
  - resource: ../../../src/control/UniSystem.java
  - resource: ../../../src/tester/Tester.java
  - resource: ../../../rust/app/src/main.rs
  - resource: ../../../rust/app/src/srms.rs
  - resource: ../../../rust/app/src/pcs.rs
  - resource: ../../../rust/app/src/tgms.rs
  - resource: ../../../rust/app/src/tas.rs
  - resource: ../../../rust/app-cases/
  - resource: ../../../rust/DECISIONS.md
generated:
  by: "claude-code"
  at: "2026-12-15T17:00:00+00:00"
verified: []
status: draft
tags: [subsystems, menus, cases, bugs]
---

# Subsystems, coverage and kept bugs

> **This wiki is not evidence.** Menu labels here are copied from the Rust source, which is checked against Java recordings. If a label or a bug description disagrees with running the Java program, the program wins.

## Top menu

`University Management System`: 1 Student Registration Management Subsystem, 2 Course Management Subsystem, 3 Tutorial Group Management Subsystem, 4 Teaching Assignment Subsystem, 5 Exit. Every menu reads its choice with `Scanner.nextInt`, so `1,000` and `+5` are numbers, and end of input crashes with `NoSuchElementException`.

Cases: `main_exit`, `main_invalid_then_exit`, `main_grouping_number`, `main_eof_immediately`, `smoke_eof`. `unicode_digits_and_hex` crosses several subsystems with Arabic-Indic digits and hex floats.

## Shared data

`Tester.main` builds every list once and hands the same references to several subsystems, so a change made in one subsystem shows in another.

| List | Built by | Used by |
|---|---|---|
| registrant queue | `RegistrantInitializer` (23 registrants) | SRMS |
| student list | `StudentInitializer` (from the queue) | SRMS, TGMS |
| rejected, black, removed lists | empty | SRMS |
| student course list, course history | `StudentCourseInitializer`, empty | SRMS |
| faculty list (FOCS, FOET) with their programmes, courses and programme-course links | `FacultyInitializer` | PCS; the combined course, programme and programme-course lists also go to SRMS, TGMS and TAS |
| tutorial group list | `TutGroupInitializer` | TGMS, TAS |
| waiting list history | empty | TGMS |
| tutor list and tutor links | `TutorInitializer`, `TutorCourseInitializer`, `TutGrpCourseInitializer`, `TutorTutGroupInitializer` | TAS |

## The register

| Subsystem | Rust | Menus (below the subsystem menu) | Cases |
|---|---|---|---|
| **SRMS**, Student Registration Management | [`srms.rs`](../../../rust/app/src/srms.rs) | Student Management (Registration: add registrant, add student from queue, add student manually, rejected registrants, set registration status; About Student: list, amend; Blacklist: show, add, remove back, remove for good). Student Courses Management (apply, remove, search, list students for courses with a filter, history). Report (student roster, courses registration). | `srms_registration`, `srms_about`, `srms_blacklist`, `srms_courses`, `srms_report`, `srms_fee_filter_min`, `srms_sort_bug`, `srms_tuition_npe` |
| **PCS**, Programme and Course Management | [`pcs.rs`](../../../rust/app/src/pcs.rs) | Faculty choice: FOCS, FOET, course taken by each faculty, search for course details, faculty overall report. Per faculty: Programme Management (add, remove, edit, list, add or remove a course, programme course list, summary report) and Course Management (add, remove, edit, course material, course list, course per programme). | `pcs_browse`, `pcs_programme`, `pcs_course`, `pcs_course_fee_edge`, `pcs_remove_programmes`, `pcs_remove_all_courses`, `pcs_material_counts`, `pcs_eof_in_course_add` |
| **TGMS**, Tutorial Group Management | [`tgms.rs`](../../../rust/app/src/tgms.rs) | Tutorial Group Administration (creation and modification: add, remove, merge, set capacity; representatives: add, change, remove; group information). Tutorial Group Student Management (add, remove, change group, list, search, waiting list queue). Reports (group summary, waiting list). | `tgms_admin_groups`, `tgms_admin_reps`, `tgms_students`, `tgms_report`, `tgms_capacity_crash` |
| **TAS**, Teaching Assignment | [`tas.rs`](../../../rust/app/src/tas.rs) | Tutor Management (add tutorial groups to a tutor, list them, search or list courses by tutor, filter tutors by ID, name, age, gender or education level). Course Tutor Management (assign tutor to courses, add tutor to a group for a course, search or list tutors for a course). Report (tutor-course summary, tutor workload). | `tas_tutor`, `tas_course`, `tas_age_crash`, `tas_age_overflow`, `tas_age_eof` |

## Known bugs kept

The port reproduces these on purpose ([DECISIONS D-5](../../../rust/DECISIONS.md)). Fixing one is a separate, named change.

| Bug | Where (Java) | Seen in case |
|---|---|---|
| `DoublyLinkedList.sort()` relinks the nodes but keeps the old `head` and `tail`. Sorted listings can lose rows, later adds can vanish, and a later `get` can throw `NullPointerException`. | `adt/DoublyLinkedList.java`; called from SRMS listings and the TGMS group list | `srms_sort_bug` |
| A student whose tuition due date was never set crashes the overdue check in the blacklist screen with `NullPointerException`. | `boundary/StudentManagementUI.java` | `srms_tuition_npe` |
| The tuition-fee filter applies the minimum only when a maximum is also set (`passTuitionFeeFilter` tests `maxFeeFilter > 0` twice). | `control/StudentCoursesManagement.java` | `srms_fee_filter_min` |
| Removing a course material never lowers its count: the stored type names are title case and the switch compares upper case. | `control/CourseManagement.java` | `pcs_material_counts` |
| A tutorial group capacity or count of 11+ digits passes `^\d+$`, then `Integer.parseInt` throws `NumberFormatException`. | `boundary/TutorialGroupAdministrationUI.java` | `tgms_capacity_crash` |
| TGMS group lookups ignore the programme ID and take the last group with a matching ID. | `boundary/TutorialGroupAdministrationUI.java` | no case isolates it (group IDs are unique in the seed data) |
| Filtering tutors by age uses `nextInt`: a non-number throws `InputMismatchException`, a number over `Integer.MAX_VALUE` throws it with the number, and end of input throws `NoSuchElementException`. | `boundary/TutorManagementUI.java` | `tas_age_crash`, `tas_age_overflow`, `tas_age_eof` |
| End of input anywhere crashes: `NoSuchElementException` from `nextInt`, `NoSuchElementException: No line found` from `nextLine`. | every `Scanner` | `main_eof_immediately`, `smoke_eof`, `pcs_eof_in_course_add` |
| Misspelled text: "Appove registrant?", "Serach for Course Details"; the top menu calls PCS "Course Management Subsystem". | `boundary/StudentManagementUI.java`, `boundary/ProgrammeCourseSubsystemUI.java`, `boundary/UniSystemUI.java` | `srms_registration`, `pcs_browse` |

To cover a bug that no case reaches: write the `.in`, record it with `rust/tools/record.py`, check the `.out` ends where you meant, and update this table.
