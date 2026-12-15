# Decisions

Why the port is built the way it is. Each entry is a choice someone could reasonably undo, the reason it was made, and what undoing it would cost. Newest decisions go at the end; a decision that is replaced stays, marked **Superseded by D-n**.

## D-1. The Java program is the oracle, checked by recordings

**Decision.** Correctness means "prints the same bytes, exits with the same status and crashes with the same exception as the Java program for the same input". It is checked by recorded sessions in `app-cases/`, not by tests written from reading the Java.

**Why.** The program is a console UI with many small formatting details (column widths, `Double.toString`, `%.2f`, blank lines between screens) and many bugs. Reading the source misses some of them; running it does not.

**Cost of undoing.** Without recordings, any refactor can silently change output.

## D-2. Record one line at a time, not by piping stdin

**Decision.** `tools/record.py` starts the JVM with a pipe on stdin and writes the next input line only when a JVM thread is blocked in `read(0)` (seen in `/proc/<pid>/task/*/syscall`) and the pipe has been empty for 30 ms (`FIONREAD`). When the program blocks and no lines are left, it closes stdin.

**Why.** The Java code creates a new `Scanner(System.in)` in many methods. Each scanner reads a buffer of up to 1024 characters from `System.in` and keeps whatever it does not use. With all input piped at once, the first scanner swallows every line and later scanners see end of input. A person typing at a console never hits this, because the console hands over one line per read. Feeding one line per blocking read reproduces the console.

The Rust `Scanner` reads one line per `read` call (`java::io::read_chunk`), which matches the console. So the Rust binary can take the whole input on a pipe and still behave as the console does, and `tests/app_cases.rs` simply pipes the `.in` file.

**Cost of undoing.** Recording by pipe would record the program losing input, which is not what users see.

## D-3. `UMS_TODAY` pins the date

**Decision.** `java::LocalDate::now()` returns the date in the environment variable `UMS_TODAY` (`yyyy-MM-dd`) when it is set, and the local date otherwise. Java cannot be pinned the same way without changing `src/`, so the recorder lets Java read the real clock and stores the date of the run in `NAME.today`; the replay sets `UMS_TODAY` from that file. Re-recording on another day changes `.today` and any dates in `.out` together.

**Why.** Due dates (`plusWeeks(2)`), "overdue" checks and registration dates reach the output. Without a pinned date the recordings would go stale the next day.

**Cost of undoing.** Recordings would have to be regenerated daily.

## D-4. Record in UTF-8 and `en_US`

**Decision.** The recorder runs Java with `-Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8 -Duser.language=en -Duser.country=US`.

**Why.** `Scanner` number patterns, `String.format` and `Double.toString` output depend on the default locale, and `System.out` encodes with the console's charset. The Rust port always behaves as `en_US` with UTF-8 output. Pinning Java to the same settings makes the recordings independent of the machine that made them.

**Cost of undoing.** A recording made on a machine with another locale would not match the port, and the port would look wrong when it is not.

## D-5. Keep the original's bugs

**Decision.** Bugs that reach the console are reproduced: the `DoublyLinkedList.sort` stale head and tail, the tuition-fee filter that ignores the minimum, course material counts that never go down, the uncaught exceptions on bad input, the misspelled labels. See the "Known bugs kept" section of the wiki's subsystem register for the list.

**Why.** The port's job is to be the same program in another language. A fixed bug is a behaviour change, and it would make the recordings disagree, which hides real regressions behind expected ones.

**Cost of undoing.** None technically. Do it as a separate change that says which bug it fixes, updates or drops the affected recordings by re-recording from a fixed Java, and adds a decision here.

## D-6. The `adt` lists are ported node for node, on an arena

**Decision.** `DoublyLinkedList` is `java::DList`: nodes in a `Vec`, links as indices, `head` and `tail` stored separately. `ArrayList` is `AList` (a `Vec<Option<T>>`, nulls allowed), and `LinkedQueue` is `Queue` (a `VecDeque`). All three are reference types (`Rc<RefCell<..>>`), so clones share state as Java references do.

**Why.** `DoublyLinkedList.sort()` relinks the nodes but keeps the old `head` and `tail`. After a sort, iteration from `head` can see only part of the chain, `add` can attach to a node no longer at the end, and `getNodeAtIndex` can return `null`. The outputs this gives are not "sorted" or "unsorted"; they depend on the exact pointer structure. Java-verified examples are in the unit test `sort_keeps_stale_head_and_tail_like_java`. An arena keeps that structure exactly, without `unsafe` and without reference cycles.

`ArrayList` and `LinkedQueue` have no visible quirks, so standard containers are enough.

**Cost of undoing.** Using `Vec` for `DList` would sort correctly and break `srms_sort_bug` and the tutorial group listings.

## D-7. Scanners stay where the Java put them

**Decision.** Every `new Scanner(System.in)` in the Java becomes `Scanner::new()` at the same point in the Rust. Java `static` scanners (`ProgrammeCourseSubsystem.scanner`, `ProgrammeManagement.scanner`, `CourseManagement.scanner`) become `thread_local!` scanners in `pcs.rs`, shared for the program's life. Static UI objects become `thread_local!` too.

**Why.** Where scanners are created decides which scanner sees which line, and, at end of input, which exception is thrown (`NoSuchElementException` from `nextInt` versus `NoSuchElementException: No line found` from `nextLine`). A scanner that reads with `nextInt()` keeps the rest of the line in its own buffer, so a later `nextLine()` on the same scanner returns that rest, while a fresh scanner reads the next line.

**Cost of undoing.** Sharing one scanner everywhere would change which prompts appear to be skipped and break several recordings.

## D-8. Uncaught exceptions end the program as in Java

**Decision.** `java::crash(text)` flushes stdout, prints `Exception in thread "main" <text>` on stderr and exits with status 1. `java::npe(message)` builds the JDK's helpful `NullPointerException` message. The replay test compares the first stderr line; the stack trace is not reproduced.

**Why.** Many inputs crash the Java program (end of input, `3000000000` for an age, `99999999999` for a capacity, a student with no tuition due date). Users see the exception line. The stack trace is long, and nobody reads past its first line, so it is not worth tying the Rust to JVM frame names.

**Cost of undoing.** Returning errors instead would change the exit status and the output.

## D-9. A Java runtime layer, checked by its own oracle

**Decision.** The parts of the JDK whose output reaches the console live in `app/src/java/` and are checked against a table generated by Java (`tools/oracle/NumberOracle.java` writes `app/src/java/number_oracle.tsv`; `src/java/oracle.rs` checks every line). The table covers:

- `Double.toString`: the JDK 19+ rule. Take the shortest digit string that round-trips, at least 2 digits. Among strings of that length pick the one closest to the value, ties to an even last digit. So `4.9E-324`, `1.0E23`, `2.0E-3` print as Java prints them.
- `String.format("%.Nf")`: Java rounds the shortest round-trip digits (the ones `Double.toString` would print) half up, not the exact binary value. So `0.125` gives `0.13` and `1.005` gives `1.01`.
- `Integer.parseInt`: optional sign, then digits where any BMP Unicode decimal digit counts (`Character.digit`). Supplementary-plane digits are surrogate pairs in Java and fail.
- `Double.parseDouble`: Java's decimal syntax, including `NaN`, `Infinity`, the `fFdD` suffixes and hex floats (`0x1.8p1`, the binary exponent is required). Hex floats are rounded half-even, including subnormals, with overflow to infinity.
- `Scanner.nextInt`/`hasNextInt`: the `en_US` integer pattern (digits from any plane, or comma groups of three), then commas removed and `parseInt`, so `1,000` is 1000 and `𝟏` matches the pattern but fails to parse.
- `Scanner.nextDouble`/`hasNextDouble`: decimal, hex float (the dot is required) or signed `NaN`/`Infinity`/`∞`. Commas are removed and BMP non-ASCII digits turned into ASCII, then `parseDouble`. `∞` matches the pattern and then fails to parse, giving `InputMismatchException: For input string: "∞"`.
- Which code points are digits (`\p{javaDigit}`), for all 1,114,112 code points.
- `toUpperCase`/`toLowerCase`: Java 21 uses Unicode 15 and Rust uses a newer version. 138 code points differ; `text.rs` keeps them in a generated exception table and uses Rust's mapping for the rest, so context rules such as the final sigma still apply.
- `equalsIgnoreCase`: same UTF-16 length, and each pair of code points is equal, or equal after simple upper-casing, or equal after simple lower-casing of the upper-cased forms. So `ſ` equals `s`, the Kelvin sign equals `k`, and `İ` equals `i`.

**Why.** Each of these reaches the output (prices, CGPAs, IDs, menu choices) or decides which branch runs. The cases in `app-cases/` only cover the inputs someone thought to type; the oracle covers the edges. It found 13 `Double.toString` mismatches, missing hex float support and 138 case mapping differences that no recording had hit.

**Cost of undoing.** Rust's `{}` prints `100000000000000000000000` where Java prints `1.0E23`, and `5` where Java prints `5.0`; Rust's `{:.2}` rounds the binary value, so `1.005` gives `1.00` where Java gives `1.01`.

## D-10. Entities are shared mutable references with Java's `equals`

**Decision.** Entities are `R<T> = Rc<RefCell<T>>`. Each implements `JObj` with the Java class's `equals` (`jeq`) and `toString` (`jstr`), and `compareTo` (`jcmp`) where the Java class is `Comparable`. `Student extends Registrant` becomes a `Student` that holds its `Registrant` in a `reg` field. Static ID counters (`Student`, `Tutor`, `TutorialGroup`) are `thread_local!` cells. Classes that do not override `toString` print `entity.Course@0` and the like; Java prints an identity hash there, which no recorded path reaches.

**Why.** The Java code puts the same object in several lists (a student in the student list, a tutorial group and the blacklist), changes it through one list and reads it through another. `contains`, `positionOf` and `remove` use `equals`, which for some classes compares IDs and for others is identity. Shared references and an explicit `jeq` keep both.

**Cost of undoing.** Copying values would make edits through one list invisible in the others.

## D-11. No `unsafe`, no panics

**Decision.** `unsafe_code` is forbidden. Clippy denies `unwrap`, `expect` and `panic!` outside tests. A missing value the Java would dereference goes to `java::npe` with the Java message instead of a panic.

**Why.** A Rust panic prints a different message and exits with status 101. Every way the Java program fails has a Java message, so the Rust should fail with that message.

## D-12. Known gaps

These differences are known, judged unlikely to matter, and not covered by a case or the oracle:

- **Final sigma next to an unknown character.** Rust decides final sigma with its newer Unicode tables. A capital sigma next to a character Unicode 15 does not know may lower-case differently.
- **`equalsIgnoreCase` across planes.** Two strings with the same UTF-16 length but a different number of code points are compared pair by pair in Rust and unit by unit in Java.
- **Malformed UTF-8 input.** Rust replaces bad bytes with `U+FFFD` using `from_utf8_lossy`; Java's decoder may emit a different number of replacement characters.
- **Non-UTF-8 consoles.** Rust always writes UTF-8. Java writes in the console's charset.
- **Time zone.** `LocalDate.now()` uses the local time zone through chrono, as Java uses the JVM default zone. They agree unless the two are configured differently.
- **Stack traces.** Only the first line of a crash is reproduced (D-8).
- **Default `toString`.** `entity.Course@0` and the like stand in for Java's identity hash (D-10).
