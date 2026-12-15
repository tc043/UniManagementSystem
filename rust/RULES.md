# Rules for changing the port

1. **The Java program is the oracle.** When the Rust output differs from a recording, fix the Rust. Never edit a `.out`, `.exit` or `.today` file by hand, and never edit `number_oracle.tsv` by hand. Regenerate them from Java.
2. **Keep the bugs.** The port reproduces the Java program's behaviour, including its bugs: the `DoublyLinkedList.sort` that keeps a stale head and tail, the misspelled prompts ("Appove", "Serach"), the tuition-fee filter that ignores a minimum fee unless a maximum is also set, the uncaught exceptions. If you want to fix a bug, fix it in a separate, named change that also changes the Java or adds a decision to [DECISIONS.md](DECISIONS.md) saying the port now departs from the original.
3. **Do not change `src/`.** The Java sources are the reference. The recorder compiles them as they are.
4. **Every behaviour change comes with a case.** A new code path gets an input in `app-cases/`, recorded from Java, in the same change. Check the recorded `.out` ends where you meant it to. An input that drifts off-script still records something valid, but it tests less than you think.
5. **One console read is one line.** Where the Java code makes `new Scanner(System.in)`, the Rust makes a new `Scanner` in the same place, and a `static` scanner stays one shared scanner. Moving a scanner changes which input lines get lost.
6. **Crash like Java.** An uncaught Java exception becomes `java::crash` (or `java::npe`) with the same exception text: stdout flushed, `Exception in thread "main" ...` on stderr, exit status 1. Do not turn a crash into an error message.
7. **No `unsafe`, no panics.** `unsafe_code` is forbidden, and `unwrap`, `expect` and `panic!` are denied by clippy outside tests. Use `#[expect(lint, reason = "...")]` rather than `#[allow]` when a lint must be silenced.
8. **Green before commit.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all pass.
9. **Record the why.** A choice someone could reasonably undo goes in [DECISIONS.md](DECISIONS.md). A new Java-to-Rust mapping goes in [MAP.md](MAP.md).
