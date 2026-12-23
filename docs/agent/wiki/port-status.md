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
  - resource: ../../../tools/check.py
  - resource: "python3 tools/check.py, here and in the GitHub workflow Check (run 2026-12-23)"
  - resource: "cargo 1.97.0; openjdk 21.0.13.1 (checked 2026-12-23)"
  - resource: ../../../rattle/README.md
  - resource: ../../../rattle/tools/check.py
  - resource: ../../../rattle/tools/prove.sh
  - resource: ../../../rattle/oracle/src/main.rt
  - resource: "rattle/tools/check.py, zones.py, random_sessions.py and the oracle program on a build of rattle/ by Rattle's stage 2 compiler (run 2026-12-23)"
  - resource: "rattle/tools/prove.sh with Rattle's stage 2 compiler (run 2026-12-23)"
generated:
  by: "claude-code"
  at: "2026-12-23T06:10:00+00:00"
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

`python3 tools/check.py` runs all of these. Its parts can be named one by one.

| Check | Command | Result |
|---|---|---|
| Format and lint | `check.py lint-app lint-tui` | clean |
| Tests of `rust/app`, with the number and text oracle and the recorded cases | `check.py test-app` | 40 passed; 61 of 61 cases match (stdout bytes, exit status, first stderr line, data file) |
| Recordings are reproducible | `check.py cases` | no file differs |
| Oracle table is reproducible | `check.py table` | no line differs |
| Random sessions, Java and Rust | `check.py random` | 729 of 729 the same, in a run of four minutes |
| Sessions cut at top menus, with a new start | `check.py restart` | 858 of 858 the same in the Rust, in a run of four minutes; 22 of 22 in the Java, in the check on GitHub |
| Damaged data files, Java and Rust | `check.py damaged` | 1,384 files, 0 differ, in a run of four minutes |
| Two sessions at once, links, permissions | `check.py saving` | 36 of 36 scenarios right |

Toolchain: cargo 1.97.0, OpenJDK 21.0.13 for recording, Linux x86_64. On GitHub, the Rust checks also passed on Windows and macOS, with the runners' own Rust, and the tests on Rust 1.87 (`rust/app`) and 1.88 (`rust/tui`). `UMS_TODAY` pins each case to the date in its `.today` file.

## Full-screen interface

[`rust/tui/`](../../../rust/tui/README.md) runs the Rust port, so everything above holds for what it computes. Format and lint are clean, and `cargo test` there passes 23 tests on 2026-12-23. Two play whole sessions:

| Check | Result |
|---|---|
| The recorded cases, played with key presses | 61 of 61 print what the Java printed; 2,338 of 2,359 lines could be given with keys |
| Random keys, 40 sessions of up to 150 answers | no crash, no dead end; 400 more sessions (54,943 answers) were run once by hand |

It was also driven once in a real terminal, on Linux only: at several sizes, through a resize, quitting, and a planted crash, after which the terminal was usable and showed the Java's exception line.

## Rattle port

The sources in [`rattle/`](../../../rattle/README.md) cover everything the Rust port does. They are written against Rattle commit `3237c1496`. `prove.sh` proves that a run has **no undefined behavior**, for any input, if what Rattle trusts is right ([rattle/README.md](../../../rattle/README.md#what-it-is-and-isnt)). It proves nothing about the output, so the evidence for that is the checks below. A build by `build.sh` has no proof.

| Check | Result, 2026-12-23 |
|---|---|
| Compiles, with the compiler from stage 1 or 2: `rattle/tools/build.sh PATH/TO/rattle/rattle` | yes |
| Proof of no undefined behavior: `rattle/tools/prove.sh PATH/TO/rattle/rattle` | proved, with no axioms; two runs gave the same program, byte for byte |
| Recorded cases: `python3 rattle/tools/check.py rattle/build/app` | 61 of 61 match |
| Number and text oracle: `rattle/build/oracle rust/app/src/java/number_oracle.tsv` | 2,385,951 checks, 0 failed |
| Calendar and time zones: `python3 rattle/tools/zones.py rattle/build/oracle` | 499 zones, 11 rules, 596,986 questions, 0 wrong |
| Random sessions: `python3 rattle/tools/random_sessions.py rattle/build/app OTHER` | 166 of 166 the same as the Rust, and 82 of 82 as the Java |
| The same with `--restart` | 32 of 32 sessions the same after a new start |
| Damaged data files: `python3 rust/tools/damaged_files.py rattle/build/app OTHER` | 3,936 against the Rust and 480 against the Java, 0 differ |
| Two sessions at once, links, permissions: `python3 rust/tools/saving.py rattle/build/app OTHER` | 36 of 36 scenarios right |

`app-proved` passed all of these too. [`rattle/PROVED`](../../../rattle/PROVED) names the sources that were proved, and `python3 tools/check.py proof` tells whether they have changed since.

No recorded case reaches the time zone code, since `UMS_TODAY` pins the date, so `zones.py` checks it. No case or random session ends in a Java exception. `java::crash` and `java::npe` were tried once in a separate program: the right message on stderr, and exit status 1.

## Coverage

- **Cases:** 61 in [`rust/app-cases/`](../../../rust/app-cases/). 50 end with exit status 0, five of them by running out of input. The other 11 start from a data file that the program refuses, and end with status 1. Per-subsystem lists are in [subsystems.md](subsystems.md).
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

From the repo root, with JDK 21 and Rust on the path. The second line also builds, checks and proves the Rattle port, and needs its compiler:

```bash
python3 tools/check.py
```

```bash
python3 tools/check.py --rattle PATH/TO/rattle/rattle
```

Then update the tables above, `generated.at`, `stale_after`, and add a line to [log.md](log.md).
