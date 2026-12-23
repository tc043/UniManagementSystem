# Rattle port

The Java console program in [`../src`](../src), rewritten in [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language for code that can be proved correct. It follows the [Rust port](../rust/README.md) file by file and must behave exactly like the Java.

Rattle is a research preview. It isn't maintained, and it supports only x86-64 Linux, with AVX2.

## What it is, and isn't

- **It is proved to have no undefined behavior**, such as a read of freed memory, for any input. `tools/prove.sh` checks that and writes the proved program, `build/app-proved`.
- **The proof says nothing else.** A proved run may still stop with an error, use up its memory, run forever or print something wrong. That it does what the Java does is shown only by the [checks](#test-it).
- The proof rests on Rattle's proof checker, its reading of the source, and its models of the processor and Linux. Rattle's `docs/THREAT_MODEL.md` lists all of that, and the known holes.
- `tools/build.sh` is the quick way to build. It makes **no proof**, and Rattle makes no guarantees for its output.
- The code is in Rattle's **Rust dialect** (`#![dialect(Rust)]`). An overflow, a division by zero or a bad index stops the program instead of needing a proof.

## Build it

First build the Rattle compiler, outside this repository. You need gcc, [rustup](https://rustup.rs), network access, Bash 4.4 or later and the GNU command line tools.

```bash
git clone --depth 1 https://github.com/anthropics/rattle.git PATH/TO/rattle
cd PATH/TO/rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

Rattle's README gives four to six hours for this, on 12 cores with 32 GiB of memory. You can stop early: `tools/build.sh` needs only stage 1, which is done when the script prints `Stage 2`, and `tools/prove.sh` needs stage 2, done at `Stage 3`. On 4 cores with 15 GiB those took 3 hours 20 minutes and 26 minutes more. Starting the script again deletes all stages.

Then, from the root of this repository:

```bash
rattle/tools/build.sh PATH/TO/rattle/rattle
rattle/build/app
```

The first build also compiles Rattle's standard library and takes about three minutes, later ones about 20 seconds. Input, `UMS_TODAY` and the data file work as in the [Rust port](../rust/README.md#run-it).

## Prove it

```bash
rattle/tools/prove.sh PATH/TO/rattle/rattle
```

This proves Rattle's standard library, the port and the program, and checks the machine code against those proofs. It ends with `PROVED`. The first run takes about 25 minutes on 4 cores, 8 GB of memory and 7 GB of disk, the next ones two to five minutes.

It also writes [`PROVED`](PROVED), a checksum of the sources. Commit it. GitHub can't run the proof, but it fails when the sources no longer match that file.

After an edit, a trial shows in about a minute what is still open. It is no proof. `--only java-date-` narrows it to one module:

```bash
rattle/tools/prove.sh PATH/TO/rattle/rattle trial
```

## Test it

`python3 tools/check.py --rattle PATH/TO/rattle/rattle` builds the port, runs all checks and proves it. [Port status](../docs/agent/wiki/port-status.md) has the last results. One by one, from the root:

```bash
# The recorded cases. Names after the binary play only those.
python3 rattle/tools/check.py rattle/build/app
# How numbers and text are read and printed. Rattle has its own float formatting and Unicode tables.
rattle/build/oracle rust/app/src/java/number_oracle.tsv
# The calendar and time zones, against Python and the C library. The cases pin the date, so they can't.
python3 rattle/tools/zones.py rattle/build/oracle
# Random sessions, against the Rust port or the Java.
python3 rattle/tools/random_sessions.py rattle/build/app rust/app/target/release/uni-management-system
```

## Where it differs from the Rust

Ten files are the same text in both, and `python3 tools/check.py shared` checks that. The [code map](../docs/agent/wiki/code-map.md#from-rust-to-rattle) says where the others are. They differ in this:

- **Dates.** Rattle has no date library, so `java/date.rt` holds the calendar and `java/zone.rt` finds the time zone from `TZ`, else `/etc/localtime`, else UTC.
- **Static counters** in `entity.rt` are fields of one thread-local, since each thread-local has a type of its own in Rattle.
- **Output** in `java/io.rt` waits in a plain list of bytes. A `BufWriter` writes when the thread ends, which the proof would not take. There is no `FrontEnd`.
- **Files.** `java/file.rt` reads `UMS_DATA` as bytes.
- **Small rewordings** that Rattle takes more surely: closures for method names such as `str::to_string`, and a `static` for the table of letter case. A function pointer or a `dyn` in a thread-local compiles, but the prover does not take it.
- **Unit tests** are only in the Rust.

The [known gaps](../rust/DECISIONS.md#d-12-known-gaps) of the Rust port hold here too.
