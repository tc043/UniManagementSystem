# University Management System, Rust port

A port of the Java console program in [`../src`](../src) (entry point `tester.Tester`) to Rust. The port does what the Java program does: the same menus, prompts, output bytes and exit status. The Java program is the oracle, and bugs are fixed in both together ([DECISIONS D-13](DECISIONS.md)). The [Rattle port](../rattle/README.md) follows this one.

## Run it

Needs Rust 1.87 or later (set as `rust-version` in `Cargo.toml`).

```bash
cd rust/app && cargo run --release
```

For arrow keys and lists to pick from, there is a [full-screen interface](tui/README.md) over the same code: `cd rust/tui && cargo run --release`.

Each prompt reads one line, typed or piped. When the input runs out, the program prints `End of input.` and exits with status 0. `UMS_TODAY=yyyy-MM-dd` sets the date, in the Java too.

The data is kept in `ums-data.txt`, or in the file that `UMS_DATA` names ([DECISIONS D-17](DECISIONS.md)). `UMS_DATA=` with nothing after it keeps nothing.

## Test it

```bash
cd rust/app && cargo test
```

The three main kinds of check:

- **Recorded cases** (`tests/app_cases.rs`). Every `app-cases/NAME.in` was run through the Java program by `tools/record.py`. The test feeds the same input to the Rust binary and compares stdout byte for byte, the exit status, the first stderr line and the data file that is left. `UMS_CASE=srms cargo test --test app_cases` runs only the cases whose name contains `srms`.
- **Number and text oracle** (`src/java/oracle.rs`). `tools/oracle/NumberOracle.java` asks Java 21 how it parses and prints numbers, which characters are digits and how case mapping works. It writes the answers to `src/java/number_oracle.tsv`, and the unit tests check the Rust helpers against every line and every code point.
- **The data file** (`src/data_file_tests.rs`, `tests/saving.rs`). Every kind of damage gets the right line number, and a file that was changed at random is refused or kept whole.

Three scripts compare any two builds, the Java included: `../rattle/tools/random_sessions.py` on random sessions, `tools/damaged_files.py` on damaged data files, and `tools/saving.py` on two sessions at once, links and permissions. With `--restart`, the first script cuts sessions in two, to see that saving forgets nothing. `python3 tools/check.py` in the root runs all of this.

`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean and should stay that way, here and in `rust/tui`, which has [its own tests](tui/README.md#test-it).

## Record a case

Needs `javac` and `java` (21).

```bash
python3 rust/tools/record.py NAME
```

Write the input first, one console line per line, in `rust/app-cases/NAME.in`. `NAME.today` sets the date, and `NAME.data` is the data file to start with; both are optional. The script compiles `src/` to a temp directory, runs the session in an empty directory and writes `NAME.out`, `NAME.exit` and, if the session left a data file, `NAME.saved`. With no names it re-records every case, in a few seconds, and that changes nothing unless the Java changed.

To regenerate the oracle table:

```bash
rust/tools/oracle/regen.sh
```

## Layout

| Path | What |
|---|---|
| `app/src/lib.rs` | `Tester` and `UniSystem`: opens the data, runs the top menu. |
| `app/src/university.rs`, `data_file.rs` | All the data in one struct, and the file it is kept in. |
| `app/src/main.rs` | The console program: calls `ums::run`. |
| `app/src/choices.rs`, `records.rs` | What a front end can offer and show. Not in the Java. |
| `app/src/{srms,pcs,tgms,tas}.rs` | The four subsystems, control and boundary classes together. |
| `app/src/entity.rs`, `dao.rs`, `ui.rs` | The `entity`, `dao` and `utility` packages. |
| `app/src/java/` | The parts of the Java runtime the output depends on: reading lines, `System.out`, files, `Double.toString`, `%.Nf`, `parseInt`, `parseDouble`, `LocalDate`, case mapping, and the `adt` lists. |
| `app/tests/app_cases.rs` | Replays the recorded cases. |
| `tui/` | The [full-screen interface](tui/README.md). |
| `app-cases/` | Recorded sessions: `.in`, `.today`, `.data`, and `.out`, `.exit`, `.saved`. |
| `tools/record.py` | Records cases from the Java program. |
| `tools/damaged_files.py`, `tools/saving.py` | Compare what two builds do with their data file. |
| `tools/oracle/` | Generates the number and text oracle table. |

Read next: [RULES.md](RULES.md) before changing anything, [DECISIONS.md](DECISIONS.md) for why it is built this way, [MAP.md](MAP.md) to find the Rust for a Java class, [GLOSSARY.md](GLOSSARY.md) for terms.
