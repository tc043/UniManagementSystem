# University Management System, Rust port

A port of the Java console program in [`../src`](../src) (entry point `tester.Tester`) to Rust. The port does what the Java program does: the same menus, prompts, output bytes and exit status. The Java program is the oracle, and bugs are fixed in both together ([DECISIONS D-13](DECISIONS.md)). The [Rattle port](../rattle/README.md) follows this one.

## Run it

Needs Rust 1.87 or later (set as `rust-version` in `Cargo.toml`).

```bash
cd rust/app && cargo run --release
```

For arrow keys and lists to pick from, there is a [full-screen interface](tui/README.md) over the same code: `cd rust/tui && cargo run --release`.

Each prompt reads one line, typed or piped. When the input runs out, the program prints `End of input.` and exits with status 0. `LocalDate.now()` reads the clock unless `UMS_TODAY=yyyy-MM-dd` is set.

## Test it

```bash
cd rust/app && cargo test
```

This runs two kinds of check:

- **Recorded cases** (`tests/app_cases.rs`). Every `app-cases/NAME.in` was run through the Java program by `tools/record.py`. The test feeds the same input to the Rust binary and compares stdout byte for byte, the exit status and the first stderr line. `UMS_CASE=srms cargo test --test app_cases` runs only the cases whose name contains `srms`.
- **Number and text oracle** (`src/java/oracle.rs`). `tools/oracle/NumberOracle.java` asks Java 21 how it parses and prints numbers, which characters are digits and how case mapping works. It writes the answers to `src/java/number_oracle.tsv`, and the unit tests check the Rust helpers against every line and every code point.

`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean and should stay that way, here and in `rust/tui`, which has [its own tests](tui/README.md#test-it).

## Record a case

Needs `javac` and `java` (21).

```bash
python3 rust/tools/record.py NAME
```

Write the input first, one console line per line, in `rust/app-cases/NAME.in`. The script compiles `src/` to a temp directory, pipes the input in and writes `NAME.out`, `NAME.exit` and `NAME.today`. With no names it re-records every case, in a few seconds. Re-recording is deterministic: the same inputs on the same day give the same files.

To regenerate the oracle table:

```bash
rust/tools/oracle/regen.sh
```

## Layout

| Path | What |
|---|---|
| `app/src/lib.rs` | `Tester` and `UniSystem`: seeds the data, runs the top menu. |
| `app/src/main.rs` | The console program: calls `ums::run`. |
| `app/src/records.rs` | What a front end can look up. Not in the Java. |
| `app/src/{srms,pcs,tgms,tas}.rs` | The four subsystems, control and boundary classes together. |
| `app/src/entity.rs`, `dao.rs`, `ui.rs` | The `entity`, `dao` and `utility` packages. |
| `app/src/java/` | The parts of the Java runtime the output depends on: reading lines, `System.out`, `Double.toString`, `%.Nf`, `parseInt`, `parseDouble`, `LocalDate`, case mapping, and the `adt` lists. |
| `app/tests/app_cases.rs` | Replays the recorded cases. |
| `tui/` | The [full-screen interface](tui/README.md). |
| `app-cases/` | Recorded sessions: `.in`, `.out`, `.exit`, `.today`. |
| `tools/record.py` | Records cases from the Java program. |
| `tools/oracle/` | Generates the number and text oracle table. |

Read next: [RULES.md](RULES.md) before changing anything, [DECISIONS.md](DECISIONS.md) for why it is built this way, [MAP.md](MAP.md) to find the Rust for a Java class, [GLOSSARY.md](GLOSSARY.md) for terms.
