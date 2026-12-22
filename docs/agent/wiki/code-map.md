---
type: map
title: Code map
description: Where the Java original and the Rust port live, how the Java packages map to Rust files, and which paths are generated.
sources:
  - resource: ../../../ReadMe.txt
  - resource: ../../../src/
  - resource: ../../../rust/README.md
  - resource: ../../../rust/MAP.md
  - resource: ../../../rust/app/Cargo.toml
  - resource: ../../../rust/tools/record.py
  - resource: "git ls-files (run 2026-12-22)"
generated:
  by: "claude-code"
  at: "2026-12-22T12:00:00+00:00"
verified: []
status: draft
tags: [code, layout, port]
---

# Code map

> **This wiki is not evidence.** [rust/MAP.md](../../../rust/MAP.md) is the authority on the class-by-class mapping; this page only points.

## Top level

| Path | What it is |
|---|---|
| [`src/`](../../../src/) | The Java original and the oracle for the port. Edit only together with the Rust. Packages below. |
| [`ReadMe.txt`](../../../ReadMe.txt) | The authors' readme: how to run the Java in an IDE, and the Rust port. |
| `build.xml`, `manifest.mf`, `nbproject/` | NetBeans/Ant project files for the Java. |
| `build/` | Compiled Java classes committed by the authors. Not used by the recorder, which compiles `src/` itself. |
| [`rust/`](../../../rust/) | The Rust port, its tests, recordings, tools and docs. |
| [`AGENTS.md`](../../../AGENTS.md) | Rules for agent sessions. |
| [`docs/agent/wiki/`](index.md) | This wiki. |

## Java packages in `src/`

| Package | What it holds |
|---|---|
| `tester` | `Tester.main`: builds every list from the `dao` initializers and starts `control.UniSystem`. |
| `control` | One class per feature: the subsystem menus and the logic (`StudentManagement`, `CourseManagement`, `TutorialGroupAdministration`, `TutorManagement`, ...). |
| `boundary` | The matching `...UI` classes: prompts, tables and input reading. All input goes through `utility.Input`. |
| `entity` | Plain data classes: `Registrant`, `Student extends Registrant`, `Course`, `Programme`, `Faculty`, `TutorialGroup`, `Tutor`, the association classes and `Filter`. |
| `dao` | Seed data: nine `...Initializer` classes, no files or database. |
| `adt` | Hand-written collections: `DoublyLinkedList`, `ArrayList`, `LinkedQueue` and their interfaces. |
| `utility` | `UI` static helpers, `Menu` and `Input`, the only reader of standard input. |

## Rust port in `rust/`

| Path | What it is |
|---|---|
| [`rust/app/src/main.rs`](../../../rust/app/src/main.rs) | `Tester` + `UniSystem` + the top menu. [`code_references.rs`](../../../rust/app/src/code_references.rs) is `CodeReferences`, which carries renames to other records. |
| [`rust/app/src/srms.rs`](../../../rust/app/src/srms.rs), [`pcs.rs`](../../../rust/app/src/pcs.rs), [`tgms.rs`](../../../rust/app/src/tgms.rs), [`tas.rs`](../../../rust/app/src/tas.rs) | The four subsystems, each with its `control` and `boundary` classes merged. See [subsystems](subsystems.md). |
| [`rust/app/src/entity.rs`](../../../rust/app/src/entity.rs), [`dao.rs`](../../../rust/app/src/dao.rs), [`ui.rs`](../../../rust/app/src/ui.rs) | The `entity`, `dao` and `utility` packages. |
| [`rust/app/src/java/`](../../../rust/app/src/java/) | The JDK behaviour the output depends on: `io.rs` (line input, `System.out`), `num.rs` (`Double.toString`, `%.Nf`, `parseInt`, `parseDouble`), `text.rs` (case mapping, `equalsIgnoreCase`, padding), `date.rs` (`LocalDate`, `UMS_TODAY`), `list.rs` (the `adt` package), `mod.rs` (`crash`, `npe`). |
| [`rust/app/src/java/oracle.rs`](../../../rust/app/src/java/oracle.rs) + `number_oracle.tsv` | Unit tests that check `java/` against a table Java generated. **Generated: never edit the TSV.** |
| [`rust/app/tests/app_cases.rs`](../../../rust/app/tests/app_cases.rs) | Replays every recorded case against the Rust binary. |
| [`rust/app-cases/`](../../../rust/app-cases/) | Recorded Java sessions: `NAME.in`, `.out`, `.exit`, `.today`. **Generated: never edit by hand.** |
| [`rust/tools/record.py`](../../../rust/tools/record.py) | Records cases by running the Java program on them. Needs JDK 21. |
| [`rust/tools/oracle/`](../../../rust/tools/oracle/) | `NumberOracle.java` and `regen.sh`, which regenerate `number_oracle.tsv`. |
| [`rust/README.md`](../../../rust/README.md), [`RULES.md`](../../../rust/RULES.md), [`DECISIONS.md`](../../../rust/DECISIONS.md), [`MAP.md`](../../../rust/MAP.md), [`GLOSSARY.md`](../../../rust/GLOSSARY.md) | The port's own docs: how to run and test, rules, design decisions, the Java-to-Rust map, terms. |
| `rust/app/target/` | Cargo build output, gitignored. |

## Finding the Rust for a Java method

The Rust doc comments name the Java they port, for example ``/// `UI.confirmUI(s)`.`` So:

```bash
grep -rn 'confirmUI' rust/app/src
```
