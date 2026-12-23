# University Management System

A console program for the paperwork of a university. It registers students, manages programmes and courses, runs tutorial groups and assigns tutors.

```
:: University Management System ::

 1. Student Registration Management Subsystem      2. Course Management Subsystem
 3. Tutorial Group Management Subsystem            4. Teaching Assignment Subsystem
 5. Exit

Enter your option:
```

It is written in Java, on list and queue classes of its own ([`src/adt`](src/adt)). It starts with sample data, so there is something to try right away, and it [remembers what you change](#your-data).

## What it does

| Subsystem | What you can do |
|---|---|
| **Student registration** | Take in applicants and accept or reject them, keep a blacklist, add students to courses, work out fees |
| **Courses** | Add, edit and remove programmes and courses for two faculties, link them, print reports |
| **Tutorial groups** | Create, merge and size groups, choose representatives, move students, manage the waiting list |
| **Teaching assignment** | Add and remove tutors, assign them to courses and groups, filter them, see their workload |

## Run it

You need [JDK](https://adoptium.net) 20 or later. From this folder:

```bash
javac -d out -sourcepath src src/tester/Tester.java
java -cp out tester.Tester
```

Or open the folder as a project in NetBeans, IntelliJ IDEA or Eclipse, and run the class `tester.Tester`.

Type the number of a menu option and press Enter. After `(Y/N)`, type `y` or `n`. Enter alone means no.

A programme or course can't be removed while a student has it. Before a student, group or tutor is removed, the program says what goes too.

## Your data

The program saves what you did every time it shows a menu, in `ums-data.txt` in the folder you start it from. The next time you start it there, it goes on from that file. All versions write the same format, so each can open what another saved.

- To begin again with the sample data, delete or move the file.
- To keep the file elsewhere, set the environment variable `UMS_DATA` to its name. Set it to nothing and the program saves nothing.
- If the program ends in the middle of a form, what you typed since the last menu is lost.
- The file is plain text and not encrypted. Anyone who can open it can read it.
- If you run the program twice on the same file, only the first one to save can go on saving. The other says that its changes are not saved.

## Full-screen version

Arrow keys, lists to pick from and scrolling, in the terminal. It needs [Rust](https://rustup.rs) 1.88 or later:

```bash
cd rust/tui && cargo run --release
```

![A menu on the left and a table of tutors on the right](docs/images/tui-menu.png)

It is the Rust version below with [another screen in front](rust/tui/README.md).

## Three versions

The same program is here in three languages. The Java is the original, and the other two are tested to give exactly the same output.

| Version | Folder | Run it | Good to know |
|---|---|---|---|
| Java | [`src`](src) | See above | The original |
| Rust | [`rust`](rust/README.md) | `cd rust/app && cargo run --release` | Needs Rust 1.87 or later |
| Rattle | [`rattle`](rattle/README.md) | `rattle/build/app`, once built | [Proved](rattle/README.md#what-it-is-and-isnt) free of memory errors. Only for x86-64 Linux, and its compiler takes hours to build |

To check everything, with JDK 21, Rust and Python 3.10 or later:

```bash
python3 tools/check.py
```

It takes about two minutes, and leaves out the Rattle version unless you name its compiler. GitHub runs the same on every pull request and on `main`.

Changing the code? Read [`AGENTS.md`](AGENTS.md) first: a fix has to go into all three versions. The [wiki](docs/agent/wiki/index.md) says where everything is.
