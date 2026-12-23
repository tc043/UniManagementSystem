# Decisions

Why the ports are built the way they are. An entry is a choice that someone could reasonably undo. New ones go at the end. An entry that is replaced is deleted and its number is not used again: D-2, D-5 and D-7 are only in git.

## D-1. The Java program is the oracle, checked by recordings

Correct means: the same bytes, exit status and exception as the Java for the same input. Recorded sessions in `app-cases/` check that, not tests written from reading the Java. The output is full of small details, such as column widths, number formats and blank lines. Reading the source misses some of them, running it does not.

A bug in the Java passes that. So `tools/rules.py` also checks the data and the reports against rules that take nothing from the programs.

## D-3. `UMS_TODAY` pins the date

All programs take the date from the environment variable `UMS_TODAY` (`yyyy-MM-dd`), and use the real date if it is not set or not a real day. Due dates and registration dates reach the output, so without this the recordings would go stale overnight. A case's date is in `NAME.today`.

## D-4. Record in UTF-8 and `en_US`

`String.format` depends on Java's locale, and `System.out` on the console's charset. The recorder sets both, so a recording doesn't depend on the machine. The ports always behave as `en_US` with UTF-8.

## D-6. The `adt` lists are ported node for node

`DoublyLinkedList` is `DList` in `java/list.rs`: nodes in a `Vec`, links as indices, `head` and `tail` stored separately. `LinkedQueue` is `Queue`, a `VecDeque`. Both are shared references, as in Java. A plain `Vec` would do since `sort()` is fixed (D-13), but this mirrors the Java method for method.

A list remembers where the last look by index ended, so a loop with `get(i)` takes one pass. To find a student or group among many, use a map or set of the standard library, and only for that: the order of the output comes from the lists.

## D-8. An uncaught exception ends the program as in Java

`java::crash(text)` flushes stdout, prints `Exception in thread "main" <text>` on stderr and exits with status 1. `java::npe(message)` does it for a `NullPointerException`. No known input does this any more, but one that nobody has found should still look the same. The stack trace is not reproduced, and the tests compare only the first line of stderr.

## D-9. A Java runtime layer, checked by its own table

What the JDK does to the output is in `app/src/java/`. The cases only cover what someone thought to type, so `tools/oracle/NumberOracle.java` also asks Java 21 for its answers and writes them to `number_oracle.tsv`. `java/oracle.rs` checks every line, and every code point. What differs from plain Rust:

- **`Double.toString`** gives the shortest digits that round-trip, at least two: `5.0`, `1.0E23`, `4.9E-324`.
- **`%.2f`** rounds those digits half up, not the binary value: `1.005` gives `1.01`, where Rust gives `1.00`.
- **`parseInt`** takes the decimal digits of any script, except those outside the BMP.
- **`parseDouble`** takes `NaN`, `Infinity`, a final `f` or `d`, and hex floats such as `0x1.8p1`.
- **Lengths**, padding and `substring` count UTF-16 units. Half a surrogate pair prints as `?`.
- **Letter case** follows Unicode 15, as Java 21 does. Rust's version is newer, so `java/text.rs` lists the characters that differ.
- **`equalsIgnoreCase`** compares character by character, upper case first and then lower: `ſ` equals `s`.

## D-10. Entities are shared references with Java's `equals`

The Java keeps one object in several lists, changes it through one and reads it through another. So an entity is `R<T>`, which is `Rc<RefCell<T>>`. The trait `JObj` gives it Java's `equals` (`jeq`), `toString` (`jstr`) and `compareTo` (`jcmp`). For some classes `equals` compares IDs, for others identity.

## D-11. No `unsafe`, no panics

A Rust panic prints another message than Java and exits with status 101. So `unsafe` is forbidden, and Clippy denies `unwrap`, `expect` and `panic!` outside tests. A missing value goes to `java::npe`.

## D-12. Known gaps

Where the ports differ from the Java, or may. Judged not to matter, and not covered by a case or the table:

- **Final sigma.** In lower case, a capital sigma next to `İ` can come out as `σ` where Java has `ς`, or the other way round. The same may happen next to a character that is newer than Unicode 15.
- **`equalsIgnoreCase`** on strings of the same UTF-16 length but a different number of characters.
- **Input that is not UTF-8.** The number of replacement characters may differ.
- **Consoles that are not UTF-8.** Java writes in the console's charset, the ports in UTF-8.
- **Time zone.** They agree unless Java's default zone is set to something else than the system's.
- **Stack traces** after the first line (D-8).
- **`UMS_DATA` with letters outside ASCII.** Without a UTF-8 locale, Java can't open such a file. The ports can.
- **The year 10000.** Java writes `+10000-01-01`, the ports leave out the `+`. None of them loads a file with such a date.
- **`toString` of a class that has none.** The ports print `entity.Course@0`, Java a hash.

## D-13. Bugs are fixed in all programs

A bug is fixed in the Java and in both ports in one change, and the cases are recorded again. A fix on one side only would hide real mistakes behind expected differences. The original behaviour is in git before commit `8c9ae7b`. Fixed so far, without typos and the like:

| Area | What was wrong | Cases |
|---|---|---|
| All | Piped input was lost, and the end of input crashed (D-14). | `main_eof_immediately`, `tas_age_eof` |
| All | Changes in PCS did not show in the other subsystems (D-15). | `pcs_changes_in_srms`, `pcs_changes_in_tgms_tas` |
| All | A name could be blank or have blanks around it. A CGPA of -0 was kept as -0.0. | `blank_names` |
| List | Sorting lost elements. | `srms_sort` |
| SRMS | Blacklisting a student with no due date crashed. The ten newest or oldest of fewer students came with `null` rows. | `srms_blacklist_no_due_date`, `srms_student_list_short` |
| SRMS | One person could be registered twice. The same name and email are refused now, unless that student was removed. | `srms_registered_twice`, `srms_approve_twice` |
| SRMS | A blacklisted student kept the place in the tutorial group and the queue, and one removed for good the courses. | `srms_blacklist_places`, `srms_blacklist_old_data`, `data_older_places` |
| SRMS | A course code of both faculties enrolled a student twice, charged for both courses, or left no way out of the electives form. A programme's course is now the one of its own faculty. | `srms_same_main`, `srms_same_elective`, `srms_enrolled_twice` |
| SRMS | A fee of 0 stood for "not enrolled". A form with free courses only was cancelled, and a student with one could be in a course twice. | `srms_free_course` |
| SRMS | Dropping a course could leave a fee below 0 after a price like 1e20, and gave two more weeks to pay. The fee is summed again now, and a price is 100,000 at most. | `srms_fee_sum`, `pcs_course_fee_edge` |
| SRMS | Dropping all courses left an unpaid fee of 0, and a student without a fee could be switched to unpaid. | `srms_course_filters`, `srms_no_fee_to_pay` |
| SRMS | The minimum fee did nothing without a maximum. "Paid" let unpaid students through. A repeated code repeated the rows. | `srms_fee_filter_min`, `srms_course_filters` |
| SRMS | The reports divided by zero (no case), took the first enrolment's price for all, left out students with free courses, and counted the courses of blacklisted ones. | `srms_report_prices`, `srms_sort`, `pcs_changes_in_srms` |
| PCS | Removing a programme dropped its course links before it was confirmed, and its queue stayed marked as waiting. A programme could be renamed to an ID in use. | `pcs_programme_course_fixes`, `pcs_remove_programme_with_queue` |
| PCS | A programme or course could be removed while in use, and left its links behind. One taken from a programme stayed with its tutorial groups. | `pcs_remove_in_use`, `pcs_code_in_both`, `pcs_remove_course_from_programme` |
| PCS | A course could take a code of the other faculty. Renaming one left the past enrolments on the old code, and in an older file with such a code moved the records of the other course. | `pcs_code_elsewhere`, `pcs_code_in_both`, `pcs_rename_code_in_both` |
| PCS | Adding a course refused decimal prices. Editing one took `NaN` and negative prices. | `pcs_course_fee_edge` |
| PCS | Material counts never went down. A material could be added twice, and outlive or lose its course. | `pcs_material_counts`, `pcs_programme_course_fixes` |
| TGMS | Numbers of 11 or more digits crashed. Any number of groups could be added at once, and large capacities added up to less than 0. Both have a limit now. | `tgms_big_numbers`, `data_older_places` |
| TGMS | A capacity could go below the number enrolled, and the queue ignored it. A student could change to the same group, stay representative after leaving, never queue again, or be in two groups. Cancelling used up group IDs. | `tgms_group_fixes`, `tgms_admin_groups` |
| TGMS | A removed or merged group left its courses and tutors behind. A merge lost the representative, and dropped the second group's tutor for a course that both had one for without a word. | `tgms_group_links` |
| TGMS | A student whom an older data file marks as placed, without a group or a queue, was never offered for the waiting list. | `data_older_marks` |
| TGMS | After a no, adding students to the waiting list went on to the next one, with no way out. | `tgms_students` |
| TAS | An age that is not a number crashed. A missing tutor printed as `null`. The reports counted assignments, not courses, and a tutor with two roles in a course twice. | `tas_age_invalid`, `tas_course` |
| TAS | A new or merged group could not get a tutor for any course, and the refusal did not say why. A course that no tutor has was listed and offered like the others, and then refused. | `tas_new_groups`, `tas_no_groups`, `tas_course`, `tas_nothing_to_assign` |
| Sample data | People, groups and tutors had courses or groups of another programme, or that don't exist. Two courses had the wrong type in their programme. One person was registered twice. | `data_save`, `tas_course` |

Not a bug: "Add New Student Manually" works while registration is closed. It is the office's own way in.

## D-14. One reader for all input, one line for each prompt

`utility.Input` has the only `Scanner` on `System.in`, and `java::io::ask` is the same in the ports. Every prompt reads a whole line and parses that. When there is none left, the program prints `End of input.` and exits with status 0. The Java used to open 40 scanners. Each read ahead into its own buffer, so with piped input the first one swallowed everything.

A blank line at a menu is therefore an invalid choice, and `1,000` is not a number.

## D-15. A change reaches everything that depends on it

The faculties own the programmes and courses. The other subsystems hold combined lists, which `University` fills again when PCS returns to the top menu. `CodeReferences` carries a rename to everything that holds the ID or code, past enrolments too.

What is in use can't be removed, since nobody asked to lose the records that need it. What does go takes its links along, so nothing points to something that is gone. The wiki has [the list](../docs/agent/wiki/subsystems.md#what-goes-along). Some of it is a choice:

- An unpaid fee is still owed after a blacklisting, and after a removal for good.
- Rejected registrants, removed students and past enrolments keep the code of what is gone, as history.
- If both groups of a merge have a representative, or a tutor for one course, the first group's stays.

In an older data file, both faculties may use one course code. For a student or a tutorial group it means the course of the own faculty, and renaming or removing one course leaves the other's records alone. The row of a tutor does not say which course it means, so it stays with the other course. When a course is renamed, the tutors of its groups get a row for the new code too.

**Known limits.**

- A new course can take the code of a removed one. Past enrolments then seem to be of the new course.
- An older data file may hold a student whose programme or course is gone, or a tutorial group that no menu reaches since its programme was removed.
- Dropping all courses and enrolling again gives two new weeks to pay.

## D-16. The full-screen interface stands in for the console

The Rust port tells a `FrontEnd` (`java/io.rs`) what it shows and what it asks. Each question is a `Question` (`ui.rs`) with its text, its `Kind`, the choices it takes and the value it replaces. The front end answers with the line that someone would type. With none, the console prints the text and reads a line.

The rules live between the prompts, so a second set of screens would copy them, and the recordings could not check the copy. This way they check the interface too. A new `Kind` does not compile until the interface handles it.

**Cost.** The interface can do only what the console can: a form that can't be left halfway there can't be left here.

## D-17. The data is kept in a text file

All programs load `ums-data.txt` from the working directory, or the file that `UMS_DATA` names, and write the same bytes. `dao.DataWriter` describes the format: a line is a kind and its fields, with tabs between them.

- **Why a file.** It is for one person at a console. A database would add a dependency in three languages. Text needs no library, and the recordings can compare it.
- **Saved when a menu is shown**, if something changed. A menu only comes between operations, so nothing half-done is saved. What was typed since the last one is lost if the program ends.
- **Strict.** After loading, the program makes the text again and compares. A file that it would not write itself is refused, with the number of the first wrong line, and stays as it is. So nothing is dropped without a word.
- **Older files.** Students who are not on the roll leave their tutorial group or queue on loading, and those marked as placed without a place lose the mark. The program says how many. That comes after the comparison, so it is saved like any other change.
- **Other sessions.** If the file is not as this session left it, the program leaves it alone and says that the changes are not saved. There is no lock, so two saves in the same instant can still clash.
- **Writing.** The new file is written next to the old one and renamed over it. A link stays a link, permissions stay, and a write-protected file is not replaced.
- **No login.** Anyone who can start the program can open the file.

**Cost.** A changed format needs a new version number in the first line, and code to read the old one.
