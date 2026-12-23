# Rust port

A port of the Java console program in [`../src`](../src) to Rust, with the same menus, prompts, output bytes and exit status. The rules for changing it are in [`AGENTS.md`](../AGENTS.md), the reasons for how it is built in [DECISIONS.md](DECISIONS.md), and the [code map](../docs/agent/wiki/code-map.md) says which Java class is where.

## Run it

Needs Rust 1.87 or later.

```bash
cd rust/app && cargo run --release
```

There is also a [full-screen interface](tui/README.md) over the same code.

All three programs read one line for each prompt, typed or piped. When the input runs out, they print `End of input.` and exit with status 0. Two environment variables, for the Java and the Rattle port too:

- `UMS_TODAY=yyyy-MM-dd` sets the date.
- `UMS_DATA` names the data file, by default `ums-data.txt`. With nothing after the `=`, nothing is kept.

## Test it

`python3 tools/check.py` in the root runs all of this. Its `--list` shows the parts, and [port status](../docs/agent/wiki/port-status.md) the last results.

```bash
cd rust/app && cargo test
```

- **Recorded cases** (`tests/app_cases.rs`). Each session in `app-cases/` was played on the Java. The test gives the same input to the Rust and compares stdout, the exit status, the first line of stderr and the data file. `UMS_CASE=srms cargo test --test app_cases` plays only those with `srms` in the name.
- **Numbers and text** (`src/java/oracle.rs`). A table of what Java 21 answers for parsing, printing, digits and letter case ([D-9](DECISIONS.md#d-9-a-java-runtime-layer-checked-by-its-own-table)).
- **The data file** (`src/data_file_tests.rs`, `tests/saving.rs`). Damage gets the right line number, and a file that was changed at random is refused or kept whole.

Four scripts compare any two builds, the Java included. Each says at its top how to use it:

- `rattle/tools/random_sessions.py` plays random sessions. With `--restart` it cuts sessions of one build in two, to see that saving forgets nothing. With `--rules` it checks the data that the sessions leave against [`tools/rules.py`](../tools/rules.py).
- `rust/tools/damaged_files.py` damages data files.
- `rust/tools/saving.py` tries two sessions at once, links and permissions.
- `rust/tools/big_file.py` sees that each action stays fast with 40,000 students. `--make FILE` only makes such a data file.

`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` have to be clean, here and in `rust/tui`.

## Record a case

Needs JDK 21. Write what is typed in `rust/app-cases/NAME.in`, one line for each prompt. `NAME.today` sets the date, and `NAME.data` is the data file to start with; both are optional. Then, from the root:

```bash
python3 rust/tools/record.py NAME
```

This plays the session on the Java and writes `NAME.out`, `NAME.exit` (the exit status and the first line of stderr) and, if there is a data file afterwards, `NAME.saved`. With no name it records every case again, in seconds. That changes nothing unless the Java changed.

`rust/tools/oracle/regen.sh` makes the table of numbers and text again.
