# University Management System, Rattle port

The Java console program in [`../src`](../src) (entry point `tester.Tester`), rewritten in [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language for code that can be proved correct. It follows the [Rust port](../rust/README.md) file by file and has to behave exactly like the Java program.

Rattle is a research preview. It isn't maintained, and it supports only x86-64 Linux, with AVX2.

## What it is, and isn't

- The code is in Rattle's **Rust dialect** (`#![dialect(Rust)]` at the top of each crate). An overflow, a division by zero or a bad index stops the program instead of needing a proof.
- It is built with `--unproved`. **Nothing about it is proved**, not even memory safety, and it has no contracts. Rattle makes no guarantees for such a build. The only evidence for the port is the checks below.

## Build it

The Rattle compiler has to be built from source first. You need gcc, [rustup](https://rustup.rs), network access, Bash 4.4 or later and the GNU command line tools. Clone Rattle outside this repository, which has a `rattle/` folder of its own:

```bash
git clone --depth 1 https://github.com/anthropics/rattle.git PATH/TO/rattle
cd PATH/TO/rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

Rattle's README gives four to six hours for this, on 12 cores with 32 GiB of memory. This port needs only the compiler from stage 1, `build/stage1/bootstrap`, so you can stop the script once it prints `Stage 2`. Up to there it took 3 hours 20 minutes on 4 cores with 15 GiB. Stage 1 may use 4 GiB for each job, and runs fewer jobs when less memory is free. Starting the script again deletes the stages and begins anew.

Then, from the root of this repository:

```bash
rattle/tools/build.sh PATH/TO/rattle/rattle
```

This uses the finished compiler (`build/rattle`) if there is one, else the one from stage 2 or stage 1. It writes `rattle/build/app`, the program, and `rattle/build/oracle`, a check. The first run also compiles Rattle's standard library, into `rattle/build/library`, and takes about three minutes on 4 cores. Later runs take about 20 seconds.

## Run it

```bash
rattle/build/app
```

Input, end of input and `UMS_TODAY` work as in the [Rust port](../rust/README.md#run-it).

## Test it

From the root of this repository. The first check replays the Rust port's [recorded cases](../rust/app-cases) and compares stdout byte for byte, the exit status and the first stderr line with what the Java program gave. Names after the binary run only those cases.

```bash
python3 rattle/tools/check.py rattle/build/app
```

The second compares how the port parses and prints numbers, and maps digits and letter case, with what Java 21 does, for every line of the table and every code point. It matters here because Rattle brings its own float formatting and Unicode tables.

```bash
rattle/build/oracle rust/app/src/java/number_oracle.tsv
```

The third checks the calendar and time zone code against Python and the C library. The recorded cases can't, since they pin the date with `UMS_TODAY`.

```bash
python3 rattle/tools/zones.py rattle/build/oracle
```

The fourth plays random sessions on two builds and stops if they differ. The second can be the Rust port or the Java program; the script's first lines show both.

```bash
python3 rattle/tools/random_sessions.py rattle/build/app rust/app/target/release/uni-management-system
```

### Results

On 2026-12-22, built by the stage 1 compiler from Rattle commit `3237c1496`:

| Check | Result |
|---|---|
| Recorded cases | 38 of 38 match |
| Number and text oracle | 2,385,951 checks, 0 failed |
| Calendar and time zones | 499 zones, 11 rules, 596,986 questions, 0 wrong |
| Random sessions against the Rust port | 8,440 of 8,440 the same |
| Random sessions against the Java program | 896 of 896 the same |

No case or random session ends in a Java exception, so none of these checks tests a crash.

## Layout

| Path | What |
|---|---|
| `ums/src/lib.rt` | `Tester` and `UniSystem`: seeds the data, runs the top menu. It is `main.rs` in the Rust. |
| `ums/src/*.rt`, `ums/src/java/*.rt` | One file for each file in [`rust/app/src`](../rust/app/src), with the same name. [`rust/MAP.md`](../rust/MAP.md) says which Java class is where. `java.rt` is `java/mod.rs` in the Rust. |
| `ums/src/java/zone.rt` | New: the system's time zone. |
| `app/src/main.rt` | The program: calls `ums::run`. |
| `oracle/src/main.rt` | The number and text check, which is `java/oracle.rs` in the Rust. It also answers `zones.py`. |
| `tools/build.sh` | Builds it. |
| `tools/check.py`, `tools/zones.py`, `tools/random_sessions.py` | The checks above. |
| `build/` | What `build.sh` writes. Not in git. |

## Where it differs from the Rust

`code_references`, `dao`, `pcs`, `srms`, `tas`, `tgms` and `ui` are the same text in both ports. Keep them so: `diff rust/app/src/srms.rs rattle/ums/src/srms.rt` should print nothing. The rest differ in this:

- **Dates.** Rattle has no date library, so `java/date.rt` holds the calendar and `java/zone.rt` finds the time zone from `TZ`, else `/etc/localtime`, else UTC. The Rust uses `chrono`.
- **Static counters** in `entity.rt` are fields of one thread-local. In Rattle each thread-local has a type of its own, so one plain function can't take any of them, as the Rust's `increment` does.
- **Console output** in `java/io.rt` waits in a plain list of bytes, which `flush` writes out. The Rust uses a `BufWriter`.
- **Small rewordings** that Rattle takes more surely: closures for method names such as `str::to_string`, written-out types, and a `static` for the letter-case table, in `entity.rt` and `java/{io,list,num,text}.rt`.
- **Unit tests** stay in the Rust port. The oracle's checks are a program here.

The Rust port's [known gaps](../rust/DECISIONS.md#d-12-known-gaps) are expected here too, with `java/zone.rt` in place of `chrono` for the time zone.
