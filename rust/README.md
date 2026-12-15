# University Management System, Rust port

A port of the Java console program in [`../src`](../src) (entry point `tester.Tester`) to Rust. The port keeps what the Java program does, bugs included: the same menus, prompts, output bytes, crashes and exit status. The Java program is the oracle. Where the two disagree, the port is wrong.

## Run it

Needs Rust 1.87 or later (set as `rust-version` in `Cargo.toml`).

```bash
cd rust/app && cargo run --release
```

The program reads the console line by line, as the Java one does. `LocalDate.now()` reads the clock unless `UMS_TODAY=yyyy-MM-dd` is set.

## Test it

```bash
cd rust/app && cargo test
```

This runs two kinds of check:

- **Recorded cases** (`tests/app_cases.rs`). Every `app-cases/NAME.in` was typed into the Java program by `tools/record.py`. The test feeds the same input to the Rust binary and compares stdout byte for byte, the exit status and the first stderr line. `UMS_CASE=srms cargo test --test app_cases` runs only the cases whose name contains `srms`.
- **Number and text oracle** (`src/java/oracle.rs`). `tools/oracle/NumberOracle.java` asks Java 21 how it parses and prints numbers, which characters are digits and how case mapping works. It writes the answers to `src/java/number_oracle.tsv`, and the unit tests check the Rust helpers against every line and every code point.

`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean and should stay that way.

## Record a case

Needs Linux, `javac` and `java` (21).

```bash
python3 rust/tools/record.py NAME
```

Write the input first, one console line per line, in `rust/app-cases/NAME.in`. The script compiles `src/` to `/tmp/ums-java-classes` (or `$UMS_JAVA_BUILD`), runs it on the input and writes `NAME.out`, `NAME.exit` and `NAME.today`. With no names it re-records every case. Re-recording is deterministic: the same inputs give the same files.

To regenerate the oracle table:

```bash
rust/tools/oracle/regen.sh
```

## Layout

| Path | What |
|---|---|
| `app/src/main.rs` | `Tester` and `UniSystem`: seeds the data, runs the top menu. |
| `app/src/{srms,pcs,tgms,tas}.rs` | The four subsystems, control and boundary classes together. |
| `app/src/entity.rs`, `dao.rs`, `ui.rs` | The `entity`, `dao` and `utility` packages. |
| `app/src/java/` | The parts of the Java runtime the output depends on: `Scanner`, `System.out`, `Double.toString`, `%.Nf`, `parseInt`, `parseDouble`, `LocalDate`, case mapping, and the `adt` lists. |
| `app/tests/app_cases.rs` | Replays the recorded cases. |
| `app-cases/` | Recorded sessions: `.in`, `.out`, `.exit`, `.today`. |
| `tools/record.py` | Records cases from the Java program. |
| `tools/oracle/` | Generates the number and text oracle table. |

Read next: [RULES.md](RULES.md) before changing anything, [DECISIONS.md](DECISIONS.md) for why it is built this way, [MAP.md](MAP.md) to find the Rust for a Java class, [GLOSSARY.md](GLOSSARY.md) for terms.
