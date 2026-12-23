# AGENTS.md

Rules for agent sessions in this repo. Read before editing.

**Keep this file current.** Whenever you change the layout, the tools or the working rules, update the matching line here in the same change. Last full review: 2026-12-22.

- What the repo is, the subsystems, port status and the code map: [`docs/agent/wiki/index.md`](docs/agent/wiki/index.md).
- How to run, test and record the Rust port: [`rust/README.md`](rust/README.md). Rules for changing it: [`rust/RULES.md`](rust/RULES.md).
- How to build and test the Rattle port: [`rattle/README.md`](rattle/README.md).

## The three programs

- `src/` is the original Java console program (entry point `tester.Tester`). It is the **oracle** for both ports. Edit it only to fix a bug or make a change the user asked for, with both ports in step.
- `rust/` is a Rust port that must behave exactly like it: same output bytes, same exit status, same exception line on a crash. `rust/tui/` is a full-screen interface over it. It adds no rules of its own, and has no Java or Rattle version.
- `rattle/` is a port of the Rust to Rattle, Anthropic's Rust-like language, that must behave the same way. `rattle/tools/prove.sh` proves that it has no undefined behavior, and nothing more. `rattle/tools/build.sh` builds it with no proof.

## Working rules

- When a port and the Java disagree, fix the port, unless the Java has the bug. Never hand-edit `rust/app-cases/*.{out,exit,today}` or `rust/app/src/java/number_oracle.tsv`; regenerate them with `rust/tools/record.py` and `rust/tools/oracle/regen.sh`.
- A behaviour change or bug fix goes to all three programs in one change: the Java first, then the Rust, then re-record, then the Rattle. Add a bug to the table in `rust/DECISIONS.md` D-13.
- A behaviour change comes with a recorded case in the same change.
- Before committing Rust, in `rust/app` and in `rust/tui`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Before committing Rattle: `rattle/tools/build.sh PATH/TO/rattle/rattle`, `python3 rattle/tools/check.py rattle/build/app`, `rattle/build/oracle rust/app/src/java/number_oracle.tsv`, `python3 rattle/tools/zones.py rattle/build/oracle`. Then `rattle/tools/prove.sh PATH/TO/rattle/rattle`, which has to end with `PROVED`; it needs the compiler from stage 2. `rattle/tools/random_sessions.py` compares any two of the three programs on random input. The compiler takes hours to build; if you have none, say that the Rattle port is unchecked and unproved.
- Keep each `.rt` file close to its `.rs` twin. `rattle/README.md` lists the differences.
- A changed prompt or menu can cost `rust/tui` its list or buttons for it: look at `rust/tui/src/control.rs` too.
- In both ports: no `unsafe`, no `unwrap`/`expect`/`panic!` outside tests. Only the Rust's lints enforce it. A Java crash becomes `java::crash` or `java::npe`.
- In the Java, read input only through `utility.Input`; a second `Scanner(System.in)` loses piped input. Java files use CRLF line endings.
- Recording needs JDK 21; it compiles `src/` into a temp directory and never writes to `src/` or `build/`.
- After a change that affects coverage, gaps or check results, update `docs/agent/wiki/port-status.md` (and `subsystems.md` if needed) and add a line to `docs/agent/wiki/log.md`.
- Keep answers short and plain.
