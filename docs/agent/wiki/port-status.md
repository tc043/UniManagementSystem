---
type: status
title: Port status
sources:
  - resource: ../../../tools/check.py
  - resource: ../../../rust/app-cases/
  - resource: ../../../rattle/PROVED
  - resource: "python3 tools/check.py, and the same scripts on a build of rattle/ (run 2026-12-23, commit 33352c2)"
  - resource: "cargo 1.97.0; OpenJDK 21.0.13.1; Rattle commit 3237c1496, stage 2 compiler"
generated:
  by: "claude-code"
  at: "2026-12-23T10:15:00+00:00"
verified: []
status: draft
stale_after: "2027-01-22T00:00:00+00:00"
---

# Port status

Everything in the Java is in both ports. No check finds a difference. These are the results of 2026-12-23, on x86-64 Linux:

| Check, and its part of `tools/check.py` | Rust port | Rattle port (`rattle`) |
|---|---|---|
| Recorded cases (`test-app`) | 61 of 61 the same | 61 of 61 the same |
| Numbers and text, against Java's table of 18,422 lines and for every code point (`test-app`) | all the same | 2,385,951 checks, 0 failed |
| Random sessions, against the Java (`random`) | 729 of 729 the same | 82 of 82 the same |
| Random sessions, against the Rust | | 166 of 166 the same |
| Sessions cut in two, with a new start (`restart`) | 858 of 858 the same; the Java 22 of 22 | 32 of 32 the same |
| Damaged data files, against the Java (`damaged`) | 1,384 files, 0 differ | 480 files, 0 differ; 3,936 against the Rust, 0 differ |
| Two sessions at once, links, permissions, against the Java (`saving`) | 36 scenarios, 0 wrong | 36 scenarios, 0 wrong |
| Calendar and time zones, against Python and the C library | `chrono` does this | 596,986 questions on 499 zones and 11 rules, 0 wrong |
| All tests (`test-app`, `test-tui`) | 40 in `rust/app`, 23 in `rust/tui` | |
| Format and lint (`lint-app`, `lint-tui`) | clean | |
| Recording again (`cases`, `table`) | gives the same files | |
| Proof of no undefined behavior (`proof`) | | [proved](../../../rattle/README.md#what-it-is-and-isnt) |

The random checks play as many sessions as fit in their time. These are the longest runs of that day.

The full-screen interface plays the 61 cases with key presses, and the program prints what the Java printed. Keys can give 2,338 of the 2,359 lines.

`app-proved`, the proved Rattle program, passed the same checks as the quick build.

GitHub runs all but the Rattle column on Linux, the Rust's own checks also on Windows and macOS, and the tests on the oldest Rust that each crate allows.

## What this doesn't show

- The ports are compared with the Java. A bug in the Java is in all three, and every check passes.
- No case or random session ends in a Java exception, so none tests a crash.
- The interface's tests draw to a test screen, not to a real terminal.
- [DECISIONS D-12](../../../rust/DECISIONS.md#d-12-known-gaps) lists the known gaps of both ports.

## How to refresh

```bash
python3 tools/check.py
python3 tools/check.py --rattle PATH/TO/rattle/rattle
```

The second one needs the Rattle compiler. Then update the table, `generated` and `stale_after`.
