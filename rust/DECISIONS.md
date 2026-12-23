# Decisions

Why the port is built the way it is. Each entry is a choice someone could reasonably undo, the reason it was made, and what undoing it would cost. Newest decisions go at the end; a decision that is replaced stays, marked **Superseded by D-n**.

## D-1. The Java program is the oracle, checked by recordings

**Decision.** Correctness means "prints the same bytes, exits with the same status and crashes with the same exception as the Java program for the same input". It is checked by recorded sessions in `app-cases/`, not by tests written from reading the Java.

**Why.** The program is a console UI with many small formatting details (column widths, `Double.toString`, `%.2f`, blank lines between screens) and many bugs. Reading the source misses some of them; running it does not.

**Cost of undoing.** Without recordings, any refactor can silently change output.

## D-2. Record one line at a time, not by piping stdin

**Superseded by D-14.** The Java now has one input reader, so a pipe works.

**Decision.** `tools/record.py` starts the JVM with a pipe on stdin and writes the next input line only when a JVM thread is blocked in `read(0)` (seen in `/proc/<pid>/task/*/syscall`) and the pipe has been empty for 30 ms (`FIONREAD`). When the program blocks and no lines are left, it closes stdin.

**Why.** The Java code creates a new `Scanner(System.in)` in many methods. Each scanner reads a buffer of up to 1024 characters from `System.in` and keeps whatever it does not use. With all input piped at once, the first scanner swallows every line and later scanners see end of input. A person typing at a console never hits this, because the console hands over one line per read. Feeding one line per blocking read reproduces the console.

The Rust `Scanner` reads one line per `read` call (`java::io::read_chunk`), which matches the console. So the Rust binary can take the whole input on a pipe and still behave as the console does, and `tests/app_cases.rs` simply pipes the `.in` file.

**Cost of undoing.** Recording by pipe would record the program losing input, which is not what users see.

## D-3. `UMS_TODAY` pins the date

**Decision.** `java::LocalDate::now()` returns the date in the environment variable `UMS_TODAY` (`yyyy-MM-dd`) when it is set, and the local date otherwise. Since 2026-12-23 the Java does the same (`utility.Dates`), so a case's date is an input, written in `NAME.today`, and recording again on another day changes nothing. Anything that is not a real day in that form is ignored.

**Why.** Due dates (`plusWeeks(2)`), "overdue" checks and registration dates reach the output. Without a pinned date the recordings would go stale the next day.

**Cost of undoing.** Recordings would have to be regenerated daily.

## D-4. Record in UTF-8 and `en_US`

**Decision.** The recorder runs Java with `-Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8 -Duser.language=en -Duser.country=US`.

**Why.** `Scanner` number patterns, `String.format` and `Double.toString` output depend on the default locale, and `System.out` encodes with the console's charset. The Rust port always behaves as `en_US` with UTF-8 output. Pinning Java to the same settings makes the recordings independent of the machine that made them.

**Cost of undoing.** A recording made on a machine with another locale would not match the port, and the port would look wrong when it is not.

## D-5. Keep the original's bugs

**Superseded by D-13.** The bugs are now fixed in both programs.

**Decision.** Bugs that reach the console are reproduced: the `DoublyLinkedList.sort` stale head and tail, the tuition-fee filter that ignores the minimum, course material counts that never go down, the uncaught exceptions on bad input, the misspelled labels. See the "Known bugs kept" section of the wiki's subsystem register for the list.

**Why.** The port's job is to be the same program in another language. A fixed bug is a behaviour change, and it would make the recordings disagree, which hides real regressions behind expected ones.

**Cost of undoing.** None technically. Do it as a separate change that says which bug it fixes, updates or drops the affected recordings by re-recording from a fixed Java, and adds a decision here.

## D-6. The `adt` lists are ported node for node, on an arena

**Decision.** `DoublyLinkedList` is `java::DList`: nodes in a `Vec`, links as indices, `head` and `tail` stored separately. `LinkedQueue` is `Queue` (a `VecDeque`). The Java also had an `ArrayList` of its own, with three uses; it is gone from all three programs. Both are reference types (`Rc<RefCell<..>>`), so clones share state as Java references do.

**Why.** The original `sort()` relinked the nodes but kept the old `head` and `tail`, and what the program then printed depended on the exact pointers. An arena kept that structure without `unsafe` and without reference cycles. The sort is fixed (D-13), so the arena is no longer needed for that, but it works and mirrors the Java method for method.

**Cost of undoing.** Low. A `Vec` would now give the same output; the cases would show any slip.

## D-7. Scanners stay where the Java put them

**Superseded by D-14.** Both programs now have one shared line reader.

**Decision.** Every `new Scanner(System.in)` in the Java becomes `Scanner::new()` at the same point in the Rust. Java `static` scanners (`ProgrammeCourseSubsystem.scanner`, `ProgrammeManagement.scanner`, `CourseManagement.scanner`) become `thread_local!` scanners in `pcs.rs`, shared for the program's life. Static UI objects become `thread_local!` too.

**Why.** Where scanners are created decides which scanner sees which line, and, at end of input, which exception is thrown (`NoSuchElementException` from `nextInt` versus `NoSuchElementException: No line found` from `nextLine`). A scanner that reads with `nextInt()` keeps the rest of the line in its own buffer, so a later `nextLine()` on the same scanner returns that rest, while a fresh scanner reads the next line.

**Cost of undoing.** Sharing one scanner everywhere would change which prompts appear to be skipped and break several recordings.

## D-8. Uncaught exceptions end the program as in Java

**Decision.** `java::crash(text)` flushes stdout, prints `Exception in thread "main" <text>` on stderr and exits with status 1. `java::npe(message)` builds the JDK's helpful `NullPointerException` message. The replay test compares the first stderr line; the stack trace is not reproduced.

**Why.** When this was written many inputs crashed the Java program. Those are fixed (D-13) and no recorded case crashes, but an exception nobody has found yet should still look the same in both. Users see the exception line. The stack trace is long, and nobody reads past its first line, so it is not worth tying the Rust to JVM frame names.

**Cost of undoing.** Returning errors instead would change the exit status and the output.

## D-9. A Java runtime layer, checked by its own oracle

**Decision.** The parts of the JDK whose output reaches the console live in `app/src/java/` and are checked against a table generated by Java (`tools/oracle/NumberOracle.java` writes `app/src/java/number_oracle.tsv`; `src/java/oracle.rs` checks every line). The table covers:

- `Double.toString`: the JDK 19+ rule. Take the shortest digit string that round-trips, at least 2 digits. Among strings of that length pick the one closest to the value, ties to an even last digit. So `4.9E-324`, `1.0E23`, `2.0E-3` print as Java prints them.
- `String.format("%.Nf")`: Java rounds the shortest round-trip digits (the ones `Double.toString` would print) half up, not the exact binary value. So `0.125` gives `0.13` and `1.005` gives `1.01`.
- `Integer.parseInt`: optional sign, then digits where any BMP Unicode decimal digit counts (`Character.digit`). Supplementary-plane digits are surrogate pairs in Java and fail.
- `Double.parseDouble`: Java's decimal syntax, including `NaN`, `Infinity`, the `fFdD` suffixes and hex floats (`0x1.8p1`, the binary exponent is required). Hex floats are rounded half-even, including subnormals, with overflow to infinity.
- `String.length`, `%-Ns` padding and `substring` count UTF-16 units. A surrogate pair that `substring` cuts in half prints as `?`. Checked by a unit test and the case `srms_emoji_email`, not by the table.
- Which code points are digits (`\p{javaDigit}`), for all 1,114,112 code points.
- `toUpperCase`/`toLowerCase`: Java 21 uses Unicode 15 and Rust a newer version, which grows with each Rust release. `text.rs` lists the code points that Java maps differently, and the ranges of letters that Java gives no other case. It uses Rust's mapping for the rest, so context rules such as the final sigma still apply. The oracle passes with Rust 1.87, 1.97 and 1.100.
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
- **Names of data files.** Without a UTF-8 locale, Java can't open a `UMS_DATA` name with letters outside ASCII. The ports can.
- **The year 10000.** Java writes a date after 9999-12-31 as `+10000-01-01` and the ports without the `+`, and none of the programs loads a file with one.
- **Default `toString`.** `entity.Course@0` and the like stand in for Java's identity hash (D-10).

## D-13. Bugs are fixed in both programs

**Decision.** A bug is fixed in the Java and in the Rust (and, since it exists, in the [Rattle port](../rattle/README.md)) in one change, and the cases are re-recorded from the fixed Java. The Java stays the oracle. This replaces D-5. On 2026-12-22 every known bug was fixed. Those found later are in the table too:

| Area | Fixed |
|---|---|
| List | `DoublyLinkedList.sort()` lost elements: it kept the old head and tail and split odd sizes wrongly. |
| SRMS | Blacklisting a student with no tuition due date crashed. Listing the top or bottom ten of a short list crashed. The minimum fee filter did nothing without a maximum, and the "paid" filter let unpaid students through. Repeated codes in a filter repeated the rows. Removing all courses left an unpaid $0 fee. The reports divided by zero. "Appove". Found on 2026-12-23: with a course code that both faculties use, a student was enrolled twice or charged for both courses, and the electives form could have no way out. A programme's course is now the one of its own faculty. Removing a programme left the students of its queue marked as waiting, so they were never offered again. |
| PCS | A programme's course links were dropped before the removal was confirmed. A programme could be renamed to an ID in use. Adding a course refused decimal prices; editing one accepted `NaN` and negative values. Material counts never went down, the same material could be added twice, and materials outlived or lost their course. Course search did not trim. "Serach". |
| TGMS | Numbers of 11 or more digits crashed. Capacity could go below the number enrolled, and adding from the queue ignored it. A student could change to the group they were in. A removed student stayed representative and could never queue again, and seeded members could be queued into a second group. Cancelling used up group IDs and said "Programme not found." Up to 2 billion groups could be added at once; the limit is 100. |
| TAS | A tutor age that was not a number crashed. "Total Courses" counted assignments. A missing tutor printed as "null". Several prompts did not trim, and two messages named the wrong thing. |
| Everywhere | Piped input was lost and end of input crashed (D-14). Programmes and courses changed in PCS did not show in the other subsystems (D-15). Messages ran into the next prompt. "Press any key" needed Enter. |

**Why.** The owner asked for the bugs to be fixed. Fixing both sides keeps the recordings meaningful: a one-sided fix would hide real regressions behind expected differences.

**Cost of undoing.** The original behaviour is in the git history before commit `8c9ae7b`.

## D-14. One reader for all input, one line per prompt

**Decision.** `utility.Input` owns the only `Scanner` on `System.in`. Every prompt reads a whole line through it and parses that. When there is no line left, it prints `End of input.` and exits with status 0. The Rust has the same reader in `java::io::ask`. The recorder pipes the case file in. This replaces D-2 and D-7.

**Why.** The Java used to open 40 scanners. Each reads ahead into its own buffer, so with piped input the first one swallowed everything and the rest saw end of input, which crashed. Token reads (`nextInt`, `next`) also left the rest of the line for some later prompt, so `1 2` at a menu answered two prompts.

Small changes that follow: a blank line at a menu is an invalid choice instead of being skipped, and `1,000` is not a number.

**Cost of undoing.** The program could not be piped or scripted, and recording would need the old trick of feeding one line per blocked read.

## D-15. PCS changes reach the other subsystems

**Decision.** The faculties own the programmes and courses. When PCS returns to the top menu, `entity.University` refills the combined course and programme lists in place, since the other subsystems hold those same lists. A rename also goes through `control.CodeReferences`, which updates the ID or code in students, registrants, tutorial groups, enrolments and tutor links.

Removing a programme or course does not touch those records. A student stays in a removed programme and keeps the enrolments and fee, and the course can still be filtered on. Only its queue goes: those students can queue again.

**Known limit.** Both faculties can use one course code, and an enrolment or tutor link holds only the code. So a rename in one faculty also renames the enrolments and tutor links that belong to the other's course.

**Why.** The combined lists were built once at start-up, so a new programme could not be chosen when registering a student. Once the lists are refreshed, a rename that left the old code in other records would orphan them. Deleting people's records because a course was withdrawn would lose history nobody asked to lose.

**Cost of undoing.** The subsystems would disagree about which courses exist.

## D-16. The full-screen interface stands in for the console

**Decision.** `rust/tui` is a program of its own over the Rust port. The port tells a `FrontEnd` (`java/io.rs`) what it shows and what it asks. Each question is a `Question` (`ui.rs`): its text, its `Kind`, the choices it takes and the value it replaces. The front end answers with the line someone would type. With no front end, the console prints the text of all that and reads a line. Nothing of this is in the Java, since the console output is the same with and without it.

**Why.** The rules live between the prompts, in the four subsystem files, which are the same text as in the Rattle port. A second set of screens over the entities would copy those rules, and the recordings could not check the copy. This way the recordings check the interface too: played with key presses, they must print the same bytes.

The first version read the questions back out of the printed text. A changed prompt could lose its list or buttons without anyone noticing. Now a new kind of question does not compile until the interface handles it.

**Cost.** The interface can do only what the console can. A form that the console can't leave halfway can't be left here either. The prompts in the subsystem files say more than their Java originals do.

## D-17. The data is kept in a text file

**Decision.** All three programs load `ums-data.txt` from the working directory, or the file that `UMS_DATA` names, and save to it each time a menu is shown, if something changed. They write the same bytes. A line is a kind and its fields, with tabs between them; `dao.DataWriter` is the description of the format. The file is written next to the old one and then renamed over it. A file that the program would not write itself is refused, with the number of the first line that is wrong, and is never changed.

**Why a file, and this one.** The program is for one person at a console, so a database would add a dependency in three languages and nothing else. Plain text needs no library, can be read and compared, and lets the recordings check the saved data byte for byte.

**Why at menus.** A menu is only shown between operations, so what is saved is never half-done. What was typed since the last menu is lost if the program ends there.

**Other sessions.** Before it saves, the program reads the file again. If it is not as this session left it, someone else changed it: the program leaves it alone and says that the changes are not saved. There is no lock, so two saves in the same instant can still clash.

**Links and permissions.** A link stays a link, a new file gets the permissions of the old one, and a write-protected file is not replaced.

**Why so strict.** After loading, the program makes the text again and compares it with the file. So nothing in a file is dropped without a word, and an ID can't be given out twice.

**No login.** Anyone who can start the program can open the file, so a password would protect nothing.

**Cost.** A file from a changed format needs a new version number in its first line, and code to read the old one. Two sessions can't both save to one file.
