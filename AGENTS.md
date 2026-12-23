# AGENTS.md

Rules for changing this repo, for people and agents. Read before editing.

**Keep this file current.** If you change the layout, the tools or the rules, change the matching line here in the same change. Last full review: 2026-12-23.

- Where things are, and what the last checks gave: [`docs/agent/wiki/index.md`](docs/agent/wiki/index.md).
- Run, test and record: [`rust/README.md`](rust/README.md). Why it is built this way: [`rust/DECISIONS.md`](rust/DECISIONS.md).
- Build, test and prove the Rattle port: [`rattle/README.md`](rattle/README.md).

## The three programs

- `src/` is the original Java console program (entry point `tester.Tester`). It is the **oracle** for both ports.
- `rust/` is a Rust port that must behave exactly like it: same output bytes, same exit status, same exception line on a crash. `rust/tui/` is a full-screen interface over it. It adds no rules of its own, and has no Java or Rattle version.
- `rattle/` is a port of the Rust to Rattle, Anthropic's Rust-like language, that must behave the same way. It is proved to have no undefined behavior, and nothing more.

## Changing something

- Edit `src/` only to fix a bug or make a change the user asked for. When a port and the Java disagree, fix the port, unless the Java has the bug.
- A change in behaviour goes to all three programs in one change: the Java first, then the Rust, then record again, then the Rattle. It comes with a recorded case. A fixed bug goes into the table in [DECISIONS D-13](rust/DECISIONS.md#d-13-bugs-are-fixed-in-all-programs).
- A fix, or a feature that adds data, also gets a rule in `tools/rules.py`: what must be true of the data, whatever the programs do. It finds bugs that all three share, in the parts `rules` and `random` of the check.
- A new menu option goes into `AREAS` in `rattle/tools/random_sessions.py`, or no random session gets there.
- Never hand-edit `rust/app-cases/*.{out,exit,saved}` or `rust/app/src/java/number_oracle.tsv`. Make them again with `rust/tools/record.py` and `rust/tools/oracle/regen.sh`.
- Look at a new recording: does it end where you meant it to? An input that goes astray still records something, but tests less than you think.
- Ten files are the same text in `rust/app/src/NAME.rs` and `rattle/ums/src/NAME.rt` (`SHARED` in `tools/check.py`). Change both together, and keep the other `.rt` files close to their `.rs` twins.
- Any edit in `rattle/ums` or `rattle/app`, even to a comment, needs a new proof, and that writes `rattle/PROVED`: commit it, never edit it. If you have no Rattle compiler, which takes hours to build, say that the port is unchecked and unproved.
- A new field, list or counter goes into `dao.DataReader`, `dao.DataWriter` and both `data_file` twins, or it is forgotten when the program ends. `python3 tools/check.py restart` finds what was left out.
- A choice that someone could reasonably undo goes into [DECISIONS](rust/DECISIONS.md), and a new class or file into the [code map](docs/agent/wiki/code-map.md).

## Writing code

- In the Java, read input only through `utility.Input`: a second `Scanner(System.in)` loses piped input. Read whole lines. The files use CRLF line endings.
- Ask for a yes or no with `UI.yesOrNo` or `UI.confirmUI`. Their twins in the ports also want to know whether a yes takes something away.
- In the ports, everything the program reads is the answer to a `Question` (`ui.rs`). Give it its real `Kind` and choices, since `rust/tui` makes its lists and buttons from them.
- In the ports: no `unsafe`, and no `unwrap`, `expect` or `panic!` outside tests. Only the Rust's lints enforce it. A Java crash becomes `java::crash` or `java::npe`, never a friendly message.

## Before committing

- `python3 tools/check.py` (`--list` shows the parts). It covers all but the Rattle port, of which it only tells whether it is still the one that was proved. `--rattle PATH/TO/rattle/rattle` builds, checks and proves that too.
- If results, coverage or known gaps changed, update [`port-status.md`](docs/agent/wiki/port-status.md), and add a line to [`log.md`](docs/agent/wiki/log.md).
- Keep answers and documents short and plain. Say each thing in one place.
