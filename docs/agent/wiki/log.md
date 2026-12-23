---
type: log
title: Wiki change log
sources:
  - resource: index.md
generated:
  by: "claude-code"
  at: "2026-12-23T11:22:00+00:00"
verified: []
status: draft
---

# Wiki change log

One line for each change to the project that changed the wiki, newest first. Git has the details.

## 2026-12-23

- Added [`tools/rules.py`](../../../tools/rules.py), rules for the data and the reports, to find bugs that all three programs share.
- A data file with 30,000 students loads in under a second. It took half a minute.
- What is in use can't be removed, and what is removed takes its links with it ([what goes along](subsystems.md#what-goes-along)).
- Tutors can be added and removed.
- Every yes or no is asked in the same way.
- Fixed bugs in fees, reports, registration, course codes, tutorial groups and the sample data ([D-13](../../../rust/DECISIONS.md#d-13-bugs-are-fixed-in-all-programs)).
- Halved the documents. `rust/RULES.md` went into [AGENTS.md](../../../AGENTS.md), `rust/MAP.md` into [code-map.md](code-map.md), and `rust/GLOSSARY.md` into [subsystems.md](subsystems.md).
- Added [`tools/check.py`](../../../tools/check.py), the GitHub workflow and [`rattle/PROVED`](../../../rattle/PROVED).
- All three programs keep their data in a file (D-17). `UMS_TODAY` sets the Java's date too.
- Deleted the compiled Java from git.
- Added the full-screen interface (D-16).
- Removed the contributors' names from the code and the sample data.
- Proved that the Rattle port has no undefined behavior.

## 2026-12-22

- Added the Rattle port.
- Fixed all bugs known then in the Java and the Rust. Before, the port kept them.

## 2026-12-15

- Created the wiki, after the Rust port.
