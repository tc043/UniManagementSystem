---
type: log
title: Wiki change log
description: Changes to this wiki, newest first.
sources:
  - resource: index.md
generated:
  by: "claude-code"
  at: "2026-12-23T06:10:00+00:00"
verified: []
status: draft
---

# Wiki change log

## 2026-12-23

- Proved that the Rattle port has no undefined behavior, with the new `rattle/tools/prove.sh` and Rattle's stage 2 compiler. The port's code didn't change. [index.md](index.md), [code-map.md](code-map.md), [port-status.md](port-status.md) and [AGENTS.md](../../../AGENTS.md) no longer say that nothing is proved.
- `ReadMe.txt` became [`README.md`](../../../README.md), rewritten in Markdown. Updated [code-map.md](code-map.md).
- Removed the four contributors' names: the `@author` lines in `src/`, and four sample applicants, who have made-up names and `example.com` addresses now, in all three programs. Re-recorded the 15 cases that show them, regenerated `RegistrantInitializer.class` in `build/`, proved the Rattle port again and refreshed [port-status.md](port-status.md).
- Added the full-screen interface [`rust/tui/`](../../../rust/tui/README.md). For it, `rust/app` became a library, `ums` (`lib.rs`), with a small console program (`main.rs`), and got `FrontEnd` and `records.rs` ([DECISIONS D-16](../../../rust/DECISIONS.md)). The console output did not change. Updated [index.md](index.md), [code-map.md](code-map.md), [port-status.md](port-status.md) and [AGENTS.md](../../../AGENTS.md).
- All three programs now keep their data in `ums-data.txt` ([DECISIONS D-17](../../../rust/DECISIONS.md)). New rows in [code-map.md](code-map.md) and [subsystems.md](subsystems.md), and 23 new cases, so 61. A case can start from a data file (`.data`), and the one it leaves is recorded (`.saved`). `UMS_TODAY` pins the Java's date too, so `.today` is written by hand now.
- Fixed in all three programs: a course code that both faculties use enrolled a student twice, charged for both courses, or left no way out of the electives form; removing a programme stranded the students in its queue. Cases `srms_same_main`, `srms_same_elective`, `srms_enrolled_twice`, `pcs_remove_programme_with_queue`.
- `rust/tui` no longer reads the questions out of the printed text: the port says what it asks ([DECISIONS D-16](../../../rust/DECISIONS.md)).
- Tidied the Java: no `ArrayList` of its own, records in place of 14 parameters, no dead code. The recordings did not change by it.
- Added [`tools/check.py`](../../../tools/check.py), which runs every check, a GitHub workflow that runs it on each push, and [`rattle/PROVED`](../../../rattle/PROVED), which tells whether the Rattle port is still the one that was proved. Updated the rules in [index.md](index.md) and [AGENTS.md](../../../AGENTS.md).
- Two reviews found the course and queue bugs above, and more in the new code: a session could save over what another had saved, saving dropped the file's permissions, and `rust/tui` offered choices that the program refuses. All fixed. Proved the Rattle port again and refreshed [port-status.md](port-status.md).
- The GitHub workflow no longer runs twice for a push to a branch with a pull request: only for pull requests, for `main`, and by hand.
- Deleted `build/`, the compiled Java from 2025, and gitignored it. It still had the bugs that were fixed in `src/`. Updated [code-map.md](code-map.md) and [AGENTS.md](../../../AGENTS.md).

## 2026-12-22

- Fixed every known bug in the Java and the Rust together ([DECISIONS D-13 to D-15](../../../rust/DECISIONS.md)). Rules here, in [AGENTS.md](../../../AGENTS.md) and in [RULES](../../../rust/RULES.md) now say to fix bugs in both programs instead of keeping them.
- [subsystems.md](subsystems.md): the kept-bugs table became a fixed-bugs table. Dropped the row on the TGMS group lookup, which was wrong: callers only pass the groups of the chosen programme.
- Cases went from 32 to 37. Renamed: `srms_sort_bug` to `srms_sort`, `srms_tuition_npe` to `srms_blacklist_no_due_date`, `tgms_capacity_crash` to `tgms_big_numbers`, `tas_age_crash` to `tas_age_invalid`; `tas_age_overflow` merged into the last one. New: `srms_course_filters`, `srms_student_list_short`, `pcs_programme_course_fixes`, `tgms_group_fixes`, `pcs_changes_in_srms`, `pcs_changes_in_tgms_tas`.
- `record.py` now pipes the input in and runs the cases in parallel; it no longer needs Linux.
- Refreshed the results in [port-status.md](port-status.md).
- Fixed a Rust-only crash on long emails with emoji, found in review of the pull request: `substring` counted code points where Java counts UTF-16 units. New case `srms_emoji_email`, so 38 cases.
- Added the Rattle port in [`rattle/`](../../../rattle/README.md) (commit `400e428`) to [index.md](index.md), [code-map.md](code-map.md) and [port-status.md](port-status.md). The rules here and in [AGENTS.md](../../../AGENTS.md) now cover three programs. It is built without proofs. Rattle's stage 1 compiler accepted it unchanged. 38 of 38 cases match, the oracle and the time zone check have 0 failures, and 8,440 random sessions match the Rust and 896 the Java.

## 2026-12-15

- Created the wiki: [index.md](index.md), [code-map.md](code-map.md), [subsystems.md](subsystems.md), [port-status.md](port-status.md) and this log, after the Rust port landed in `rust/` (commit `a33a8d6`) and its docs (README, RULES, DECISIONS, MAP, GLOSSARY) were written.
- Added cases `srms_fee_filter_min` and `pcs_material_counts`, recorded from Java, for the two kept bugs no case reached; updated [subsystems.md](subsystems.md).
- Recorded the first check results in [port-status.md](port-status.md): fmt and clippy clean, 15 unit tests pass, 32 of 32 cases match, and re-recording and oracle regeneration are byte-identical.
