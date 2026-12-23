---
type: status
title: Port status
description: What the Rust and Rattle ports cover, the last results of their checks, the toolchains they ran on, the known gaps, and how to refresh this page.
sources:
  - resource: ../../../rust/README.md
  - resource: ../../../rust/DECISIONS.md
  - resource: ../../../rust/app/tests/app_cases.rs
  - resource: ../../../rust/app/src/java/oracle.rs
  - resource: ../../../rust/app-cases/
  - resource: "cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test (run in rust/app and rust/tui, 2026-12-23)"
  - resource: "python3 rust/tools/record.py, full re-record then git status (run 2026-12-22)"
  - resource: "cargo 1.97.0; openjdk 21.0.13.1 (checked 2026-12-22)"
  - resource: ../../../rattle/README.md
  - resource: ../../../rattle/tools/check.py
  - resource: ../../../rattle/tools/prove.sh
  - resource: ../../../rattle/oracle/src/main.rt
  - resource: "rattle/tools/check.py, zones.py, random_sessions.py and the oracle program on a build of rattle/ by Rattle's stage 2 compiler (run 2026-12-23)"
  - resource: "rattle/tools/prove.sh with Rattle's stage 2 compiler (run 2026-12-23)"
generated:
  by: "claude-code"
  at: "2026-12-23T02:50:00+00:00"
verified: []
status: draft
stale_after: "2027-01-22T00:00:00+00:00"
tags: [status, tests, port]
---

# Port status

> **This wiki is not evidence.** The numbers below are from the runs named in `sources`. After `stale_after`, or after any change under `rust/` or `rattle/`, rerun the checks in [How to refresh](#how-to-refresh) before trusting them.

## Summary

Every Java class in `src/` is ported to Rust ([rust/MAP.md](../../../rust/MAP.md)). All four subsystems and every menu are reachable in the Rust binary. The Rust port matches the Java program on every recorded case and on every line of the number and text oracle.

The [Rattle port](#rattle-port) has the same code, file by file. It is proved to have no undefined behavior, and nothing more.

## Rust checks, last run 2026-12-23

| Check | Command (in `rust/app`) | Result |
|---|---|---|
| Format | `cargo fmt --check` | clean |
| Lint | `cargo clippy --all-targets -- -D warnings` | clean |
| Unit tests, including the oracle | `cargo test` (unit) | 15 passed |
| Recorded cases | `cargo test --test app_cases` | 38 of 38 match (stdout bytes, exit status, first stderr line) |
| Recordings are reproducible | `python3 rust/tools/record.py` from the repo root, then `git status rust/app-cases` | no file changed |
| Oracle is reproducible | `rust/tools/oracle/regen.sh`, then `git status` | no file changed |

Toolchain: cargo 1.97.0 (the crate needs 1.87 or later), OpenJDK 21.0.13 for recording, Linux x86_64. 15 cases were recorded on 2026-12-23 and the rest, like the last full re-record, on 2026-12-22; `UMS_TODAY` pins the replay of each to its date.

## Full-screen interface

[`rust/tui/`](../../../rust/tui/README.md) runs the Rust port, so everything above holds for what it computes. Format and lint are clean, and `cargo test` there passes 22 tests on 2026-12-23. Two play whole sessions:

| Check | Result |
|---|---|
| The recorded cases, played with key presses | 38 of 38 print what the Java printed; 1,650 of 1,690 lines could be given with keys |
| Random keys, 40 sessions of up to 150 answers | no crash, no dead end; 400 more sessions (54,943 answers) were run once by hand |

It was also driven once in a real terminal, on Linux only: at several sizes, through a resize, quitting, and a planted crash, after which the terminal was usable and showed the Java's exception line.

## Rattle port

The sources in [`rattle/`](../../../rattle/README.md) cover everything the Rust port does. They are written against Rattle commit `3237c1496`. `prove.sh` proves that a run has **no undefined behavior**, for any input, if what Rattle trusts is right ([rattle/README.md](../../../rattle/README.md#what-it-is-and-isnt)). It proves nothing about the output, so the evidence for that is the checks below. A build by `build.sh` has no proof.

| Check | Result, 2026-12-23 |
|---|---|
| Compiles, with the compiler from stage 1 or 2: `rattle/tools/build.sh PATH/TO/rattle/rattle` | yes |
| Proof of no undefined behavior: `rattle/tools/prove.sh PATH/TO/rattle/rattle` | proved, with no axioms; two runs gave the same program, byte for byte |
| Recorded cases: `python3 rattle/tools/check.py rattle/build/app` | 38 of 38 match, and with `app-proved` too |
| Number and text oracle: `rattle/build/oracle rust/app/src/java/number_oracle.tsv` | 2,385,951 checks, 0 failed |
| Calendar and time zones: `python3 rattle/tools/zones.py rattle/build/oracle` | 499 zones, 11 rules, 596,986 questions, 0 wrong |
| Random sessions: `python3 rattle/tools/random_sessions.py rattle/build/app OTHER` | 812 of 812 the same as the Rust, and 168 of 168 as the Java; with `app-proved`, 1,792 and 288 |

No recorded case reaches the time zone code, since `UMS_TODAY` pins the date, so `zones.py` checks it. No case or random session ends in a Java exception. `java::crash` and `java::npe` were tried once in a separate program: the right message on stderr, and exit status 1.

## Coverage

- **Cases:** 38 in [`rust/app-cases/`](../../../rust/app-cases/). All end with exit status 0; four of them by running out of input. Per-subsystem lists are in [subsystems.md](subsystems.md).
- **Oracle:** about 18,400 lines from Java 21. They cover `Integer.parseInt`, `Double.parseDouble`, `Double.toString`, `%.2f`/`%.1f`/`%.0f`, `toUpperCase`/`toLowerCase` for every code point and sample strings, `equalsIgnoreCase`, and the digit value of every code point.
- **Fixed bugs:** see [subsystems.md](subsystems.md#fixed-bugs) for the case that guards each one.
- **Random sessions:** on 2026-12-22, 680 random sessions gave the same bytes in both programs, and 14,400 more in the Rust alone did not crash. Another 520 sessions full of emoji, combining marks and other non-ASCII text also matched. Those generators are not in the repo; `rattle/tools/random_sessions.py` replaces them.

## Known gaps

For the Rust port, listed with reasons in [DECISIONS D-12](../../../rust/DECISIONS.md). They are expected in the Rattle port too:

- final sigma next to a character Unicode 15 does not know
- `equalsIgnoreCase` on strings with the same UTF-16 length and different code point counts
- malformed UTF-8 input
- non-UTF-8 consoles
- time zone configuration
- stack traces after the first line
- default `toString` identity hashes

## How to refresh

From the repo root, with JDK 21 and Rust on the path (the second needs only JDK 21, the third a Rattle compiler):

```bash
for d in rust/app rust/tui; do (cd $d && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test) || break; done
```

```bash
python3 rust/tools/record.py && rust/tools/oracle/regen.sh && git status --short rust/
```

```bash
rattle/tools/build.sh PATH/TO/rattle/rattle && rattle/tools/prove.sh PATH/TO/rattle/rattle && python3 rattle/tools/check.py rattle/build/app && rattle/build/oracle rust/app/src/java/number_oracle.tsv
```

A re-record on a new date rewrites every `.today`, and the `.out` files wherever a date is printed. That is expected. Any other diff is a real change in the Java run or the recorder: investigate it, don't commit over it. Then update the tables above, `generated.at`, `stale_after`, and add a line to [log.md](log.md).
