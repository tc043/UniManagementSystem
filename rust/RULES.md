# Rules for changing the port

1. **The Java program is the oracle.** When the Rust output differs from a recording, fix the Rust. Never edit a `.out`, `.exit` or `.today` file by hand, and never edit `number_oracle.tsv` by hand. Regenerate them from Java.
2. **Fix bugs in every program.** A bug found in the Java is fixed in the Java, in the Rust and in the [Rattle port](../rattle/README.md) in one change, the cases are re-recorded, and the fix is added to the table in [DECISIONS.md](DECISIONS.md) D-13. Never fix one side only: the replay fails, and it should.
3. **Do not change `src/` for any other reason** than a bug fix or a change someone asked for. The recorder compiles it as it is. Its files use CRLF line endings.
4. **Every behaviour change comes with a case.** A new code path gets an input in `app-cases/`, recorded from Java, in the same change. Check the recorded `.out` ends where you meant it to. An input that drifts off-script still records something valid, but it tests less than you think.
5. **One reader, whole lines.** All input goes through `utility.Input.nextLine()` in Java and `java::next_line()` in Rust. Never open another `Scanner(System.in)`, and never read a token: parse the line. The one stand-in is a `FrontEnd` ([DECISIONS D-16](DECISIONS.md)), which gives whole lines too.
6. **Crash like Java.** An uncaught Java exception becomes `java::crash` (or `java::npe`) with the same exception text: stdout flushed, `Exception in thread "main" ...` on stderr, exit status 1. Do not turn a crash into an error message.
7. **No `unsafe`, no panics.** `unsafe_code` is forbidden, and `unwrap`, `expect` and `panic!` are denied by clippy outside tests. Use `#[expect(lint, reason = "...")]` rather than `#[allow]` when a lint must be silenced.
8. **Green before commit.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all pass, in `rust/app` and in `rust/tui`.
9. **Record the why.** A choice someone could reasonably undo goes in [DECISIONS.md](DECISIONS.md). A new Java-to-Rust mapping goes in [MAP.md](MAP.md).
