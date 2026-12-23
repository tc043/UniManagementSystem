---
type: register
title: Subsystems, coverage and fixed bugs
description: The four subsystems of the University Management System, their menus, the lists they share, the recorded cases that cover each one, and the bugs that were fixed in both programs.
sources:
  - resource: ../../../src/control/UniSystem.java
  - resource: ../../../src/tester/Tester.java
  - resource: ../../../rust/app/src/lib.rs
  - resource: ../../../rust/app/src/srms.rs
  - resource: ../../../rust/app/src/pcs.rs
  - resource: ../../../rust/app/src/tgms.rs
  - resource: ../../../rust/app/src/tas.rs
  - resource: ../../../rust/app-cases/
  - resource: ../../../rust/DECISIONS.md
generated:
  by: "claude-code"
  at: "2026-12-23T06:10:00+00:00"
verified: []
status: draft
tags: [subsystems, menus, cases, bugs]
---

# Subsystems, coverage and fixed bugs

> **This wiki is not evidence.** Menu labels here are copied from the Rust source, which is checked against Java recordings. If a label or a bug description disagrees with running the Java program, the program wins.

## Top menu

`University Management System`: 1 Student Registration Management Subsystem, 2 Course Management Subsystem, 3 Tutorial Group Management Subsystem, 4 Teaching Assignment Subsystem, 5 Exit. Every menu reads one line and parses it with `Integer.parseInt`, so `+5` is a number and `1,000` or a blank line is not. End of input ends the program with status 0.

Cases: `main_exit`, `main_invalid_then_exit`, `main_grouping_number`, `main_eof_immediately`, `smoke_eof`. `unicode_digits_and_hex` crosses several subsystems with Arabic-Indic digits and hex floats.

## Shared data

`entity.University` holds every list once, and the subsystems share it, so a change made in one subsystem shows in another. The combined course and programme lists are refilled from the faculties whenever PCS exits, and renames follow through to every record ([DECISIONS D-15](../../../rust/DECISIONS.md)). Cases: `pcs_changes_in_srms`, `pcs_changes_in_tgms_tas`.

Everything in the table below, whether registration is open, and the last student, tutor and group numbers are kept in `ums-data.txt` ([DECISIONS D-17](../../../rust/DECISIONS.md)). Cases: `data_save`, then `data_load` from the file it leaves, and the other `data_...` cases, which start from odd or damaged files.

| List | Built by | Used by |
|---|---|---|
| registrant queue | `RegistrantInitializer` (23 registrants) | SRMS |
| student list | `StudentInitializer` (from the queue) | SRMS, TGMS |
| rejected, black, removed lists | empty | SRMS |
| student course list, course history | `StudentCourseInitializer`, empty | SRMS |
| faculty list (FOCS, FOET) with their programmes, courses and programme-course links | `FacultyInitializer` | PCS, and SRMS for a programme's courses; the combined course and programme lists also go to SRMS, TGMS and TAS |
| tutorial group list | `TutGroupInitializer` | TGMS, TAS |
| waiting list history | the seeded members of the tutorial groups | TGMS |
| tutor list and tutor links | `TutorInitializer`, `TutorCourseInitializer`, `TutGrpCourseInitializer`, `TutorTutGroupInitializer` | TAS |

## The register

The Rattle port has the same four files, with the same text, in [`rattle/ums/src/`](../../../rattle/ums/src/).

| Subsystem | Rust | Menus (below the subsystem menu) | Cases |
|---|---|---|---|
| **SRMS**, Student Registration Management | [`srms.rs`](../../../rust/app/src/srms.rs) | Student Management (Registration: add registrant, add student from queue, add student manually, rejected registrants, set registration status; About Student: list, amend; Blacklist: show, add, remove back, remove for good). Student Courses Management (apply, remove, search, list students for courses with a filter, history). Report (student roster, courses registration). | `srms_registration`, `srms_about`, `srms_blacklist`, `srms_courses`, `srms_report`, `srms_fee_filter_min`, `srms_sort`, `srms_blacklist_no_due_date`, `srms_course_filters`, `srms_student_list_short`, `srms_emoji_email` |
| **PCS**, Programme and Course Management | [`pcs.rs`](../../../rust/app/src/pcs.rs) | Faculty choice: FOCS, FOET, course taken by each faculty, search for course details, faculty overall report. Per faculty: Programme Management (add, remove, edit, list, add or remove a course, programme course list, summary report) and Course Management (add, remove, edit, course material, course list, course per programme). | `pcs_browse`, `pcs_programme`, `pcs_course`, `pcs_course_fee_edge`, `pcs_remove_programmes`, `pcs_remove_all_courses`, `pcs_material_counts`, `pcs_programme_course_fixes`, `pcs_eof_in_course_add` |
| **TGMS**, Tutorial Group Management | [`tgms.rs`](../../../rust/app/src/tgms.rs) | Tutorial Group Administration (creation and modification: add, remove, merge, set capacity; representatives: add, change, remove; group information). Tutorial Group Student Management (add, remove, change group, list, search, waiting list queue). Reports (group summary, waiting list). | `tgms_admin_groups`, `tgms_admin_reps`, `tgms_students`, `tgms_report`, `tgms_big_numbers`, `tgms_group_fixes` |
| **TAS**, Teaching Assignment | [`tas.rs`](../../../rust/app/src/tas.rs) | Tutor Management (add tutorial groups to a tutor, list them, search or list courses by tutor, filter tutors by ID, name, age, gender or education level). Course Tutor Management (assign tutor to courses, add tutor to a group for a course, search or list tutors for a course). Report (tutor-course summary, tutor workload). | `tas_tutor`, `tas_course`, `tas_age_invalid`, `tas_age_eof` |

## Fixed bugs

All known bugs were fixed in both programs on 2026-12-22. [DECISIONS D-13](../../../rust/DECISIONS.md) has the full list; these cases would catch the main ones coming back.

| Bug | Where (Java) | Case |
|---|---|---|
| Sorting a list lost elements. | `adt/DoublyLinkedList.java` | `srms_sort` |
| Blacklisting a student with no tuition due date crashed. | `boundary/StudentManagementUI.java` | `srms_blacklist_no_due_date` |
| Listing ten students of a shorter list crashed. | `boundary/StudentManagementUI.java` | `srms_student_list_short` |
| Fee, payment and duplicate-code filters were wrong. | `control/StudentCoursesManagement.java` | `srms_fee_filter_min`, `srms_course_filters` |
| Programme and course edits lost links, IDs, prices or materials. | `control/ProgrammeManagement.java`, `control/CourseManagement.java` | `pcs_programme_course_fixes`, `pcs_course_fee_edge`, `pcs_material_counts` |
| Numbers of 11 or more digits crashed the tutorial group screens. | `boundary/TutorialGroupAdministrationUI.java` | `tgms_big_numbers` |
| Capacity, representative, queue and group change rules were not kept. | `control/TutorialGroupAdministration.java`, `control/TutorialGroupStudentManagement.java` | `tgms_group_fixes` |
| A tutor age that is not a number crashed. | `boundary/TutorManagementUI.java` | `tas_age_invalid` |
| End of input crashed, and piped input was lost. | `utility/Input.java` replaces 40 scanners | `main_eof_immediately`, `smoke_eof`, `pcs_eof_in_course_add`, `tas_age_eof`; every case is piped |
| A course code that both faculties use enrolled a student twice, charged for both courses, or left no way out of the electives form (found on 2026-12-23). | `control/StudentCoursesManagement.java` | `srms_same_main`, `srms_same_elective`, `srms_enrolled_twice` |
| Students in the queue of a removed programme were never offered again (found on 2026-12-23). | `control/ProgrammeManagement.java` | `pcs_remove_programme_with_queue` |
| Course and programme changes stayed inside PCS. | `control/UniSystem.java`, `control/CodeReferences.java` | `pcs_changes_in_srms`, `pcs_changes_in_tgms_tas` |

To add a case: write the `.in`, record it with `rust/tools/record.py`, check the `.out` ends where you meant, and update this page.
