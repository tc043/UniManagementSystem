# AGENTS.md

Rules for agent sessions in this repo. Read before editing.

**Keep this file current.** Whenever you change the layout, the tools or the working rules, update the matching line here in the same change. Last full review: 2026-12-22.

- What the repo is, the subsystems, port status and the code map: [`docs/agent/wiki/index.md`](docs/agent/wiki/index.md).
- How to run, test and record the Rust port: [`rust/README.md`](rust/README.md). Rules for changing it: [`rust/RULES.md`](rust/RULES.md).

## The two programs

- `src/` is the original Java console program (entry point `tester.Tester`). It is the **oracle** for the Rust. Edit it only to fix a bug or make a change the user asked for, with the Rust in step.
- `rust/` is a Rust port that must behave exactly like it: same output bytes, same exit status, same exception line on a crash.

## Working rules

- When the Rust and the Java disagree, fix the Rust, unless the Java has the bug. Never hand-edit `rust/app-cases/*.{out,exit,today}` or `rust/app/src/java/number_oracle.tsv`; regenerate them with `rust/tools/record.py` and `rust/tools/oracle/regen.sh`.
- Fix a bug in both programs in one change: the Java first, then the Rust, then re-record. Add it to the table in `rust/DECISIONS.md` D-13.
- A behaviour change in the Rust comes with a recorded case in the same change.
- Before committing Rust, in `rust/app`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- No `unsafe`, no `unwrap`/`expect`/`panic!` outside tests. A Java crash becomes `java::crash` or `java::npe`.
- In the Java, read input only through `utility.Input`; a second `Scanner(System.in)` loses piped input. Java files use CRLF line endings.
- Recording needs JDK 21; it compiles `src/` into a temp directory and never writes to `src/` or `build/`.
- After a change that affects coverage, gaps or check results, update `docs/agent/wiki/port-status.md` (and `subsystems.md` if needed) and add a line to `docs/agent/wiki/log.md`.
- Keep answers short and plain.
