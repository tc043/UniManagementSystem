# University Management System, Rattle port

The Java console program in [`../src`](../src) (entry point `tester.Tester`), rewritten in [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language for code that can be proved correct. It follows the [Rust port](../rust/README.md) file by file and has to behave exactly like the Java program.

Rattle is a research preview. It isn't maintained, and it supports only x86-64 Linux, with AVX2.

## What it is, and isn't

- The code is in Rattle's **Rust dialect** (`#![dialect(Rust)]` at the top of each crate). An overflow, a division by zero or a bad index stops the program instead of needing a proof.
- **It is proved to have no undefined behavior**, such as a read of freed memory, for any input. `tools/prove.sh` checks that and writes the proved program, `build/app-proved`. The proof uses no axioms, and it needed no proof written by hand.
- **The proof says nothing else.** It has no contracts, so a proved run may still stop with an error, use up its stack or memory, run forever or print something wrong. The [checks](#test-it) below are the evidence that it does what the Java does.
- The proof counts only if what it rests on is right: Rattle's proof checker, its reading of the source, and its models of the processor and Linux. Rattle's `docs/THREAT_MODEL.md` lists all of that, and its known holes.
- `tools/build.sh` is the quick way to build. It makes **no proof**, and Rattle makes no guarantees for its output.

## Build it

The Rattle compiler has to be built from source first. You need gcc, [rustup](https://rustup.rs), network access, Bash 4.4 or later and the GNU command line tools. Clone Rattle outside this repository, which has a `rattle/` folder of its own:

```bash
git clone --depth 1 https://github.com/anthropics/rattle.git PATH/TO/rattle
cd PATH/TO/rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

Rattle's README gives four to six hours for this, on 12 cores with 32 GiB of memory. You can stop the script early: `tools/build.sh` needs only the compiler from stage 1, so stop once it prints `Stage 2`, and `tools/prove.sh` needs the one from stage 2, so stop once it prints `Stage 3`. On 4 cores with 15 GiB, stage 1 was done after 3 hours 20 minutes, and stage 2 took 26 minutes more. That was with four compile jobs at a time in stage 2, where the script has no such limit. Stage 1 may use 4 GiB for each job, and runs fewer jobs when less memory is free. Starting the script again deletes the stages and begins anew.

Then, from the root of this repository:

```bash
rattle/tools/build.sh PATH/TO/rattle/rattle
```

This uses the finished compiler (`build/rattle`) if there is one, else the one from stage 2 or stage 1. It writes `rattle/build/app`, the program, and `rattle/build/oracle`, a check. The first run also compiles Rattle's standard library, into `rattle/build/library`, and takes about three minutes on 4 cores. Later runs take about 20 seconds.

## Prove it

```bash
rattle/tools/prove.sh PATH/TO/rattle/rattle
```

This proves Rattle's standard library, the port and the program, and then checks the machine code against those proofs. It ends with `PROVED` and writes `rattle/build/app-proved`. On 4 cores the first run took about 25 minutes, up to 8 GB of memory and about 7 GB of disk. The library's part is kept in `rattle/build/proof`, so the next run takes two to five minutes.

It also writes [`PROVED`](PROVED), a checksum of what was proved. Commit it. GitHub can't run the proof, since the compiler takes hours to build, but it fails when the sources and `PROVED` don't match, so an edit without a new proof shows.

After an edit, a trial shows in about a minute what the port leaves open. It is no proof. `--only java-date-` narrows it to one module:

```bash
rattle/tools/prove.sh PATH/TO/rattle/rattle trial
```

The script runs the steps of Rattle's Bazel rules by hand. Rattle's threat model warns that stale caches have let false claims through in such runs, so the script empties the cache of each step whose output counts.

## Run it

```bash
rattle/build/app
```

Input, end of input, `UMS_TODAY` and the data file work as in the [Rust port](../rust/README.md#run-it).

## Test it

`python3 tools/check.py --rattle PATH/TO/rattle/rattle` builds the port, runs the four checks below and proves it. To run them one by one, from the root of this repository:

The first check replays the Rust port's [recorded cases](../rust/app-cases) and compares stdout byte for byte, the exit status, the first stderr line and the data file with what the Java program gave. Names after the binary run only those cases.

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

The fourth plays random sessions on two builds and stops if they differ, in what they print or in the data file they leave. Then both start again from that file, whole or damaged. The second build can be the Rust port or the Java program; the script's first lines show both. With `--restart` and one build, it cuts sessions in two, to see that saving forgets nothing.

```bash
python3 rattle/tools/random_sessions.py rattle/build/app rust/app/target/release/uni-management-system
```

### Results

On 2026-12-23, built by the stage 2 compiler from Rattle commit `3237c1496`:

| Check | Result |
|---|---|
| Recorded cases | 61 of 61 match |
| Number and text oracle | 2,385,951 checks, 0 failed |
| Calendar and time zones | 499 zones, 11 rules, 596,986 questions, 0 wrong |
| Random sessions against the Rust port | 166 of 166 the same |
| Random sessions against the Java program | 82 of 82 the same |
| Sessions cut in two, with a new start | 32 of 32 the same |
| Damaged data files | 3,936 against the Rust port and 480 against the Java program, 0 differ |
| Two sessions at once, links and permissions | 36 of 36 scenarios right, against both |

No case or random session ends in a Java exception, so none of these checks tests a crash.

The proved program, `app-proved`, passed all of these too.

The proof was tested with two planted faults, each in a copy of `java/date.rt`: a false claim about leap years, and a read past the end of a table. A trial refused both and named the line.

## Layout

| Path | What |
|---|---|
| `ums/src/lib.rt` | `Tester` and `UniSystem`: seeds the data, runs the top menu. It is `lib.rs` in the Rust. |
| `ums/src/*.rt`, `ums/src/java/*.rt` | One file for each file in [`rust/app/src`](../rust/app/src), with the same name. [`rust/MAP.md`](../rust/MAP.md) says which Java class is where. `java.rt` is `java/mod.rs` in the Rust. |
| `ums/src/java/zone.rt` | New: the system's time zone. |
| `app/src/main.rt` | The program: calls `ums::run`. |
| `oracle/src/main.rt` | The number and text check, which is `java/oracle.rs` in the Rust. It also answers `zones.py`. |
| `tools/build.sh` | Builds it, with no proof. |
| `tools/prove.sh` | Proves it safe, and builds it with that proof. |
| `PROVED` | What was proved last: a checksum of the sources, and Rattle's commit. `tools/prove.sh` writes it. |
| `tools/proof_stamp.py` | Tells whether the sources are still the ones in `PROVED`. |
| `tools/check.py`, `tools/zones.py`, `tools/random_sessions.py` | The checks above. |
| `build/` | What the tools write. Not in git. |

## Where it differs from the Rust

Ten files are the same text in both ports: `choices`, `code_references`, `dao`, `data_file`, `pcs`, `srms`, `tas`, `tgms`, `ui` and `university`. `python3 tools/check.py shared` checks that they still are. The rest differ in this:

- **Dates.** Rattle has no date library, so `java/date.rt` holds the calendar and `java/zone.rt` finds the time zone from `TZ`, else `/etc/localtime`, else UTC. The Rust uses `chrono`.
- **Static counters** in `entity.rt` are fields of one thread-local. In Rattle each thread-local has a type of its own, so one plain function can't take any of them, as the Rust's `increment` does.
- **Console output** in `java/io.rt` waits in a plain list of bytes, which `flush` writes out. The Rust uses a `BufWriter`. It asks a question by printing its text; what the question is for goes unused.
- **Files** in `java/file.rt` go through Rattle's own `std::fs`, and `UMS_DATA` is read as bytes.
- **Small rewordings** that Rattle takes more surely: closures for method names such as `str::to_string`, written-out types, and a `static` for the letter-case table, in `entity.rt` and `java/{io,list,num,text}.rt`. A function pointer or a `dyn` in a thread-local compiles, but the prover does not take it.
- **No `FrontEnd` and no `records.rs`.** They serve the Rust's [full-screen interface](../rust/tui/README.md), which has no Rattle version.
- **Unit tests** stay in the Rust port. The oracle's checks are a program here.

The Rust port's [known gaps](../rust/DECISIONS.md#d-12-known-gaps) are expected here too, with `java/zone.rt` in place of `chrono` for the time zone.
