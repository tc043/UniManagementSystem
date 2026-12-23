# AGENTS.md

Rules for agent sessions in this repo. Read before editing.

**Keep this file current.** Whenever you change the layout, the tools or the working rules, update the matching line here in the same change. Last full review: 2026-12-23.

- What the repo is, the subsystems, port status and the code map: [`docs/agent/wiki/index.md`](docs/agent/wiki/index.md).
- How to run, test and record the Rust port: [`rust/README.md`](rust/README.md). Rules for changing it: [`rust/RULES.md`](rust/RULES.md).
- How to build and test the Rattle port: [`rattle/README.md`](rattle/README.md).
- One command for all checks: `python3 tools/check.py` (`--list` shows the parts). `.github/workflows/check.yml` runs the same on GitHub.

## The three programs

- `src/` is the original Java console program (entry point `tester.Tester`). It is the **oracle** for both ports. Edit it only to fix a bug or make a change the user asked for, with both ports in step.
- `rust/` is a Rust port that must behave exactly like it: same output bytes, same exit status, same exception line on a crash. `rust/tui/` is a full-screen interface over it. It adds no rules of its own, and has no Java or Rattle version.
- `rattle/` is a port of the Rust to Rattle, Anthropic's Rust-like language, that must behave the same way. `rattle/tools/prove.sh` proves that it has no undefined behavior, and nothing more. `rattle/tools/build.sh` builds it with no proof.

## Working rules

- When a port and the Java disagree, fix the port, unless the Java has the bug. Never hand-edit `rust/app-cases/*.{out,exit,saved}` or `rust/app/src/java/number_oracle.tsv`; regenerate them with `rust/tools/record.py` and `rust/tools/oracle/regen.sh`.
- A behaviour change or bug fix goes to all three programs in one change: the Java first, then the Rust, then re-record, then the Rattle. Add a bug to the table in `rust/DECISIONS.md` D-13.
- A behaviour change comes with a recorded case in the same change.
- Before committing: `python3 tools/check.py`. It covers the Java, the recordings, `rust/app`, `rust/tui`, the shared files, the links in the docs, and whether the Rattle port is still the one that was proved.
- Any edit in `rattle/ums` or `rattle/app`, even to a comment, needs a new proof: `python3 tools/check.py --rattle PATH/TO/rattle/rattle` with the compiler from stage 2. It builds and checks the port, and `rattle/tools/prove.sh` has to end with `PROVED`, which writes `rattle/PROVED`: commit that file, never edit it. The compiler takes hours to build; if you have none, say that the Rattle port is unchecked and unproved.
- Ten files are the same text in `rust/app/src/NAME.rs` and `rattle/ums/src/NAME.rt` (`tools/check.py` has the list). Change both together. Keep the other `.rt` files close to their `.rs` twins; `rattle/README.md` lists the differences.
- What is not in the data file is forgotten. A new field, list or counter goes into `dao.DataReader` and `dao.DataWriter` and both `data_file` twins, in one change. `python3 tools/check.py restart` finds what was left out.
- In the ports, everything the program reads is the answer to a `Question` (`ui.rs`), which says what kind it is and what it takes. `rust/tui` builds its lists and buttons from that.
- In both ports: no `unsafe`, no `unwrap`/`expect`/`panic!` outside tests. Only the Rust's lints enforce it. A Java crash becomes `java::crash` or `java::npe`.
- In the Java, read input only through `utility.Input`; a second `Scanner(System.in)` loses piped input. Java files use CRLF line endings.
- Recording needs JDK 21; it compiles `src/` into a temp directory and never writes to `src/`. You write a case's `.in`, and if you want a `.today` and a `.data`; the rest is recorded.
- After a change that affects coverage, gaps or check results, update `docs/agent/wiki/port-status.md` (and `subsystems.md` if needed) and add a line to `docs/agent/wiki/log.md`.
- Keep answers short and plain.
