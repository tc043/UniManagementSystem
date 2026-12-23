---
type: map
title: Code map
description: Where the Java original, the Rust port and the Rattle port live, how the Java packages map to Rust files and those to Rattle files, and which paths are generated.
sources:
  - resource: ../../../README.md
  - resource: ../../../src/
  - resource: ../../../rust/README.md
  - resource: ../../../rust/MAP.md
  - resource: ../../../rust/app/Cargo.toml
  - resource: ../../../rust/tui/README.md
  - resource: ../../../rust/tools/record.py
  - resource: ../../../rattle/README.md
  - resource: ../../../rattle/ums/src/
  - resource: ../../../rattle/tools/build.sh
  - resource: "git ls-files (run 2026-12-23)"
generated:
  by: "claude-code"
  at: "2026-12-23T03:30:00+00:00"
verified: []
status: draft
tags: [code, layout, port]
---

# Code map

> **This wiki is not evidence.** [rust/MAP.md](../../../rust/MAP.md) is the authority on the class-by-class mapping; this page only points.

## Top level

| Path | What it is |
|---|---|
| [`tools/check.py`](../../../tools/check.py) | Runs every check. [`.github/workflows/check.yml`](../../../.github/workflows/check.yml) runs it on GitHub. |
| [`src/`](../../../src/) | The Java original and the oracle for the ports. Edit only together with them. Packages below. |
| [`README.md`](../../../README.md) | The front page: what the program does and how to run each version. |
| `build.xml`, `manifest.mf`, `nbproject/` | NetBeans/Ant project files for the Java. |
| `build/`, `out/` | Compiled Java, from NetBeans and from the command in the README. Gitignored. |
| [`docs/images/`](../../images/) | The pictures in the READMEs. |
| [`rust/`](../../../rust/) | The Rust port, its full-screen interface, tests, recordings, tools and docs. |
| [`rattle/`](../../../rattle/) | The Rattle port, its tools and its README. It uses the Rust port's recordings and oracle table. |
| [`AGENTS.md`](../../../AGENTS.md) | Rules for agent sessions. |
| [`docs/agent/wiki/`](index.md) | This wiki. |

## Java packages in `src/`

| Package | What it holds |
|---|---|
| `tester` | `Tester.main`: opens the data and starts `control.UniSystem`. |
| `control` | One class per feature: the subsystem menus and the logic (`StudentManagement`, `CourseManagement`, `TutorialGroupAdministration`, `TutorManagement`, ...). |
| `boundary` | The matching `...UI` classes: prompts, tables and input reading. All input goes through `utility.Input`. |
| `entity` | Plain data classes: `Registrant`, `Student extends Registrant`, `Course`, `Programme`, `Faculty`, `TutorialGroup`, `Tutor`, the association classes and `Filter`. `University` holds all the lists. |
| `dao` | The sample data (`SampleData` and the `...Initializer` classes) and the data file: `DataFile` opens and saves it, `DataReader` and `DataWriter` know its format. |
| `adt` | Hand-written collections: `DoublyLinkedList`, `LinkedQueue` and their interfaces. |
| `utility` | `UI` static helpers, `Menu`, `Dates` (today, or `UMS_TODAY`) and `Input`, the only reader of standard input. |

## Rust port in `rust/`

| Path | What it is |
|---|---|
| [`rust/app/src/lib.rs`](../../../rust/app/src/lib.rs) | `Tester` + `UniSystem` + the top menu, as `ums::run`. [`main.rs`](../../../rust/app/src/main.rs) is the console program, which calls it. [`code_references.rs`](../../../rust/app/src/code_references.rs) is `CodeReferences`, which carries renames to other records. |
| [`rust/app/src/srms.rs`](../../../rust/app/src/srms.rs), [`pcs.rs`](../../../rust/app/src/pcs.rs), [`tgms.rs`](../../../rust/app/src/tgms.rs), [`tas.rs`](../../../rust/app/src/tas.rs) | The four subsystems, each with its `control` and `boundary` classes merged. See [subsystems](subsystems.md). |
| [`rust/app/src/entity.rs`](../../../rust/app/src/entity.rs), [`dao.rs`](../../../rust/app/src/dao.rs), [`ui.rs`](../../../rust/app/src/ui.rs) | The `entity`, `dao` and `utility` packages. |
| [`rust/app/src/java/`](../../../rust/app/src/java/) | The JDK behaviour the output depends on: `io.rs` (line input, `System.out`, and the `FrontEnd` that can replace both), `file.rs` (reading and writing the data file), `num.rs` (`Double.toString`, `%.Nf`, `parseInt`, `parseDouble`), `text.rs` (case mapping, `equalsIgnoreCase`, padding), `date.rs` (`LocalDate`, `UMS_TODAY`), `list.rs` (the `adt` package), `mod.rs` (`crash`, `npe`). |
| [`rust/app/src/java/oracle.rs`](../../../rust/app/src/java/oracle.rs) + `number_oracle.tsv` | Unit tests that check `java/` against a table Java generated. **Generated: never edit the TSV.** |
| [`rust/app/tests/app_cases.rs`](../../../rust/app/tests/app_cases.rs) | Replays every recorded case against the Rust binary. |
| [`rust/app-cases/`](../../../rust/app-cases/) | Recorded Java sessions. By hand: `NAME.in`, `.today`, `.data`. **Generated, never edit: `.out`, `.exit`, `.saved`.** |
| [`rust/tools/record.py`](../../../rust/tools/record.py) | Records cases by running the Java program on them. Needs JDK 21. |
| [`rust/tools/damaged_files.py`](../../../rust/tools/damaged_files.py), [`saving.py`](../../../rust/tools/saving.py) | Compare two builds on damaged data files, and on two sessions at once, links and permissions. |
| [`rust/tools/oracle/`](../../../rust/tools/oracle/) | `NumberOracle.java` and `regen.sh`, which regenerate `number_oracle.tsv`. |
| [`rust/README.md`](../../../rust/README.md), [`RULES.md`](../../../rust/RULES.md), [`DECISIONS.md`](../../../rust/DECISIONS.md), [`MAP.md`](../../../rust/MAP.md), [`GLOSSARY.md`](../../../rust/GLOSSARY.md) | The port's own docs: how to run and test, rules, design decisions, the Java-to-Rust map, terms. |
| [`rust/app/src/university.rs`](../../../rust/app/src/university.rs), [`data_file.rs`](../../../rust/app/src/data_file.rs) | All the data, and the file it is kept in ([DECISIONS D-17](../../../rust/DECISIONS.md)). |
| [`rust/app/src/choices.rs`](../../../rust/app/src/choices.rs), [`records.rs`](../../../rust/app/src/records.rs) | What a front end can offer and show. Not in the Java. |
| [`rust/tui/`](../../../rust/tui/) | The full-screen interface: a `FrontEnd` that shows the port's questions with lists and buttons ([DECISIONS D-16](../../../rust/DECISIONS.md)). Its [README](../../../rust/tui/README.md) says what each file does. |
| `rust/app/target/`, `rust/tui/target/` | Cargo build output, gitignored. |

## Rattle port in `rattle/`

Three crates in Rattle's Rust dialect: `ums` holds all the code, `app` and `oracle` are programs that use it.

| Path | What it is |
|---|---|
| [`rattle/ums/src/`](../../../rattle/ums/src/) | One `.rt` file for each `.rs` file in `rust/app/src/`, with the same name, except as below. `records.rs` has none. Ten are the same text in both. |
| [`rattle/ums/src/lib.rt`](../../../rattle/ums/src/lib.rt), [`rattle/app/src/main.rt`](../../../rattle/app/src/main.rt) | `lib.rs` and `main.rs` in the Rust: `ums::run` does the work and `app` calls it. |
| [`rattle/ums/src/java.rt`](../../../rattle/ums/src/java.rt) | `java/mod.rs` in the Rust. |
| [`rattle/ums/src/java/zone.rt`](../../../rattle/ums/src/java/zone.rt), [`date.rt`](../../../rattle/ums/src/java/date.rt) | The time zone and the calendar, written for this port. The Rust uses `chrono`. |
| [`rattle/oracle/src/main.rt`](../../../rattle/oracle/src/main.rt) | `java/oracle.rs` in the Rust: checks the port against `number_oracle.tsv`, here as a program. |
| [`rattle/tools/build.sh`](../../../rattle/tools/build.sh) | Compiles the port with a Rattle compiler that you built, and no proofs. |
| [`rattle/tools/prove.sh`](../../../rattle/tools/prove.sh) | Proves that the port has no undefined behavior, and builds it with that proof. |
| [`rattle/PROVED`](../../../rattle/PROVED) | A checksum of the sources that were proved last. Written by `prove.sh`, checked by [`proof_stamp.py`](../../../rattle/tools/proof_stamp.py). |
| [`rattle/tools/check.py`](../../../rattle/tools/check.py) | Replays every case in `rust/app-cases/` against a binary. |
| [`rattle/tools/zones.py`](../../../rattle/tools/zones.py) | Checks the calendar and time zones against Python and the C library. |
| [`rattle/tools/random_sessions.py`](../../../rattle/tools/random_sessions.py) | Plays random sessions on any two builds, the Java program included, and compares them. With `--restart`, cuts sessions of one build in two. |
| [`rattle/README.md`](../../../rattle/README.md) | How to build and test it, its results, and where it differs from the Rust. |
| `rattle/build/` | Output of `build.sh`, gitignored. |

## Finding the port of a Java method

The doc comments in both ports name the Java they port, for example ``/// `UI.confirmUI(s)`.`` So:

```bash
grep -rn 'confirmUI' rust/app/src rattle/ums/src
```
