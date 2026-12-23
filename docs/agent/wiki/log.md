---
type: log
title: Wiki change log
sources:
  - resource: index.md
generated:
  by: "claude-code"
  at: "2026-12-23T10:15:00+00:00"
verified: []
status: draft
---

# Wiki change log

One line for each change to the project that changed the wiki, newest first. Git has the details.

## 2026-12-23

- Halved the documents. `rust/RULES.md` went into [AGENTS.md](../../../AGENTS.md), `rust/MAP.md` into [code-map.md](code-map.md), and `rust/GLOSSARY.md` into [subsystems.md](subsystems.md). All results are in [port-status.md](port-status.md), and all fixed bugs in [DECISIONS D-13](../../../rust/DECISIONS.md#d-13-bugs-are-fixed-in-all-programs).
- Fixed the bugs with course codes that both faculties use, and with the queue of a removed programme.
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
