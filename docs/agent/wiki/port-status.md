---
type: status
title: Port status
description: What the Rust port covers, the last results of its tests and lints, the toolchain they ran on, the known gaps, and how to refresh this page.
sources:
  - resource: ../../../rust/README.md
  - resource: ../../../rust/DECISIONS.md
  - resource: ../../../rust/app/tests/app_cases.rs
  - resource: ../../../rust/app/src/java/oracle.rs
  - resource: ../../../rust/app-cases/
  - resource: "cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test (run in rust/app, 2026-12-22)"
  - resource: "python3 rust/tools/record.py, full re-record then git status (run 2026-12-22)"
  - resource: "cargo 1.97.0; openjdk 21.0.13.1 (checked 2026-12-22)"
generated:
  by: "claude-code"
  at: "2026-12-22T12:00:00+00:00"
verified: []
status: draft
stale_after: "2027-01-22T00:00:00+00:00"
tags: [status, tests, port]
---

# Port status

> **This wiki is not evidence.** The numbers below are from the runs named in `sources`. After `stale_after`, or after any change under `rust/`, rerun the checks in [How to refresh](#how-to-refresh) before trusting them.

## Summary

Every Java class in `src/` is ported ([rust/MAP.md](../../../rust/MAP.md)). All four subsystems and every menu are reachable in the Rust binary. The port matches the Java program on every recorded case and on every line of the number and text oracle.

## Checks, last run 2026-12-22

| Check | Command (in `rust/app`) | Result |
|---|---|---|
| Format | `cargo fmt --check` | clean |
| Lint | `cargo clippy --all-targets -- -D warnings` | clean |
| Unit tests, including the oracle | `cargo test` (unit) | 15 passed |
| Recorded cases | `cargo test --test app_cases` | 38 of 38 match (stdout bytes, exit status, first stderr line) |
| Recordings are reproducible | `python3 rust/tools/record.py` from the repo root, then `git status rust/app-cases` | no file changed |
| Oracle is reproducible | `rust/tools/oracle/regen.sh`, then `git status` | no file changed |

Toolchain: cargo 1.97.0 (the crate needs 1.87 or later), OpenJDK 21.0.13 for recording, Linux x86_64. The cases were recorded on 2026-12-22; `UMS_TODAY` pins the replay to that date.

## Coverage

- **Cases:** 38 in [`rust/app-cases/`](../../../rust/app-cases/). All end with exit status 0; four of them by running out of input. Per-subsystem lists are in [subsystems.md](subsystems.md).
- **Oracle:** about 18,400 lines from Java 21. They cover `Integer.parseInt`, `Double.parseDouble`, `Double.toString`, `%.2f`/`%.1f`/`%.0f`, `toUpperCase`/`toLowerCase` for every code point and sample strings, `equalsIgnoreCase`, and the digit value of every code point.
- **Fixed bugs:** see [subsystems.md](subsystems.md#fixed-bugs) for the case that guards each one.
- **Random sessions:** on 2026-12-22, 680 random sessions gave the same bytes in both programs, and 14,400 more in the Rust alone did not crash. Another 520 sessions full of emoji, combining marks and other non-ASCII text also matched. The generators are not in the repo.

## Known gaps

Listed with reasons in [DECISIONS D-12](../../../rust/DECISIONS.md):

- final sigma next to a character Unicode 15 does not know
- `equalsIgnoreCase` on strings with the same UTF-16 length and different code point counts
- malformed UTF-8 input
- non-UTF-8 consoles
- time zone configuration
- stack traces after the first line
- default `toString` identity hashes

## How to refresh

From the repo root, with JDK 21 and Rust on the path:

```bash
cd rust/app && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

```bash
python3 rust/tools/record.py && rust/tools/oracle/regen.sh && git status --short rust/
```

A re-record on a new date rewrites every `.today`, and the `.out` files wherever a date is printed. That is expected. Any other diff is a real change in the Java run or the recorder: investigate it, don't commit over it. Then update the table above, `generated.at`, `stale_after`, and add a line to [log.md](log.md).
