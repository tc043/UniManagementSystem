# University Management System

A console program for the paperwork of a university. It registers students, manages programmes and courses, runs tutorial groups and assigns tutors.

```
:: University Management System ::

 1. Student Registration Management Subsystem      2. Course Management Subsystem
 3. Tutorial Group Management Subsystem            4. Teaching Assignment Subsystem
 5. Exit

Enter your option:
```

It is written in Java, on list and queue classes of its own ([`src/adt`](src/adt)). It starts with sample data, so there is something to try right away. Nothing is saved when you exit.

## What it does

| Subsystem | What you can do |
|---|---|
| **Student registration** | Take in applicants and accept or reject them, keep a blacklist, add students to courses, work out fees |
| **Courses** | Add, edit and remove programmes and courses for two faculties, link them, print reports |
| **Tutorial groups** | Create, merge and size groups, choose representatives, move students, manage the waiting list |
| **Teaching assignment** | Assign tutors to courses and groups, filter tutors, see their workload |

## Run it

You need [JDK](https://adoptium.net) 20 or later. From this folder:

```bash
javac -d out -sourcepath src src/tester/Tester.java
java -cp out tester.Tester
```

Or open the folder as a project in NetBeans, IntelliJ IDEA or Eclipse, and run the class `tester.Tester`.

Type the number of a menu option and press Enter.

## Full-screen version

Arrow keys, lists to pick from and scrolling, in the terminal. It needs [Rust](https://rustup.rs) 1.88 or later:

```bash
cd rust/tui && cargo run --release
```

![A menu on the left and a table of tutors on the right](docs/images/tui-menu.png)

It is the Rust version below with another screen in front, so it follows the same rules. [More about it](rust/tui/README.md).

## Three versions

The same program is here in three languages. The Java is the original, and the other two are tested to give exactly the same output.

| Version | Folder | Run it | Good to know |
|---|---|---|---|
| Java | [`src`](src) | See above | The original |
| Rust | [`rust`](rust/README.md) | `cd rust/app && cargo run --release` | Needs Rust 1.87 or later |
| Rattle | [`rattle`](rattle/README.md) | `rattle/build/app`, once built | [Proved](rattle/README.md#what-it-is-and-isnt) free of memory errors. Only for x86-64 Linux, and its compiler takes hours to build |

To test the Rust version against recordings of the Java one:

```bash
cd rust/app && cargo test
```

Changing the code? Read [`AGENTS.md`](AGENTS.md) first: a fix has to go into all three versions. The [wiki](docs/agent/wiki/index.md) has a map of the code.
