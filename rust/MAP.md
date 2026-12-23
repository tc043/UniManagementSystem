# Map: Java to Rust

Where each Java class in [`../src`](../src) lives in the port. Paths are relative to `rust/app/src/`. The Rust doc comments name the Java method they port (``/// `UI.confirmUI(s)`.``), so `grep -rn 'methodName' rust/app/src` finds a method.

The original splits each feature into a `control` class and a `boundary` (UI) class. The port puts each subsystem's control and boundary classes in one file. Where a UI class only prints and reads, its methods became methods or free functions next to the control code that calls them.

## Entry point

| Java | Rust |
|---|---|
| `tester.Tester` | `lib.rs` `run()`, which `main.rs` calls: opens the data and runs the program |
| `control.UniSystem` | `lib.rs` `run()`: creates the four subsystems and runs the top menu |
| `control.CodeReferences` | `code_references.rs` `CodeReferences` |
| `boundary.UniSystemUI` | `lib.rs` `run()`: the top `ui::Menu` |

## `adt`

| Java | Rust |
|---|---|
| `DoublyLinkedList` | `java/list.rs` `DList` (arena of nodes, see DECISIONS D-6) |
| `LinkedQueue` | `java/list.rs` `Queue` |
| `ListInterface`, `QueueInterface` | not ported: the Rust types have the methods directly |
| element `equals`/`toString`/`compareTo` | `java/list.rs` trait `JObj` (`jeq`, `jstr`, `jcmp`) |

## `entity`

All in `entity.rs`, except `University`, which is in `university.rs`. Each is `R<T>` (`Rc<RefCell<T>>`) with a `JObj` impl.

| Java | Rust |
|---|---|
| `Course` | `Course` |
| `Faculty` | `Faculty` |
| `Filter` | `Filter` |
| `Programme` | `Programme` |
| `ProgrammeCourseAssociation` | `ProgrammeCourseAssociation` |
| `Registrant` | `Registrant` |
| `Student extends Registrant` | `Student`, with the registrant part in field `reg` |
| `StudentCourseAssociation` | `StudentCourseAssociation` |
| `Tutor` | `Tutor` |
| `TutorCourseAssociation` | `TutorCourseAssociation` |
| `TutorTutorialGrpAssociation` | `TutorTutorialGrpAssociation` |
| `TutorialGroup` | `TutorialGroup` |
| `TutorialGrpCourseAssociation` | `TutorialGrpCourseAssociation` |
| static ID generators | `entity.rs` `thread_local!` counters `STUDENT_ID`, `NUMBER_OF_STUDENT`, `TUTOR_ID`, `NUMBER_OF_TUTOR`, `GROUP_NO` |

## `dao`

The sample data is in `dao.rs`, one function per initializer. The data file is in `data_file.rs`.

| Java | Rust |
|---|---|
| `DataFile` | `data_file.rs` `open`, `save`, `report` and `java/file.rs` `DataFile` |
| `DataReader`, `DataWriter` | `data_file.rs` |
| `SampleData` | `dao.rs` |
| `FacultyInitializer.initializeFaculty` | `initialize_faculty` |
| `RegistrantInitializer.initializeRegistrant` | `initialize_registrant` (seed rows typed as `RegistrantSeed`) |
| `StudentInitializer.initializeStudent` | `initialize_student` |
| `StudentCourseInitializer.initializeStudentCourse` | `initialize_student_course` |
| `TutGroupInitializer.initializeTutGroup` | `initialize_tut_group` |
| `TutorInitializer.initializeTutor` | `initialize_tutor` |
| `TutorCourseInitializer.initializeTutorCourse` | `initialize_tutor_course` |
| `TutGrpCourseInitializer.initializeTutGrpCourse` | `initialize_tut_grp_course` |
| `TutorTutGroupInitializer.initializeTutorTutGroup` | `initialize_tutor_tut_group` |

## `utility`

| Java | Rust |
|---|---|
| `UI` (static helpers) | `ui.rs` `title`, `next_slide`, `exit`, `truncate_string`, `confirm_ui`, `message`, `press_to_cont` |
| `Menu` | `ui.rs` `Menu` |
| `Input` | `ui.rs` `Question::ask`, over `java/io.rs` `ask` |
| `Dates` | `java/date.rs` `LocalDate::now` and its parser |

## Student Registration Management Subsystem: `srms.rs`

| Java | Rust |
|---|---|
| `control.StudentRegistrationManagementSubsystem` | `StudentRegistrationManagementSubsystem` |
| `boundary.StudentRegistrationManagementUI` | the menus built in `StudentRegistrationManagementSubsystem::new` |
| `control.StudentManagement` | `StudentManagement` |
| `boundary.StudentManagementUI` | `StudentManagementUi` |
| `control.StudentCoursesManagement` | `StudentCoursesManagement` |
| `boundary.StudentCoursesManagementUI` | `StudentCoursesManagementUi` |
| `control.StudentRegistrationManagementReport` | `Report` |
| `boundary.StudentRegistrationManagementReportUI` | `Report` (merged) |

## Programme and Course Management Subsystem: `pcs.rs`

| Java | Rust |
|---|---|
| `control.ProgrammeCourseSubsystem` | `ProgrammeCourseSubsystem` |
| `boundary.ProgrammeCourseSubsystemUI` | the menu built in `ProgrammeCourseSubsystem` |
| `control.FacultyManagement` | `FacultyManagement` |
| `boundary.FacultyManagementUI` | `FACULTY_MENU` (`thread_local!`, one per class as in Java) |
| `control.ProgrammeManagement` | `ProgrammeManagement` |
| `boundary.ProgrammeManagementUI` | the menu built in `ProgrammeManagement` |
| `control.CourseManagement` | `CourseManagement` |
| `boundary.CourseManagementUI` | `COURSE_MENUS` (`thread_local!`) |

## Tutorial Group Management Subsystem: `tgms.rs`

| Java | Rust |
|---|---|
| `control.TutorialGroupManagementSubsystem` | `TutorialGroupManagementSubsystem` |
| `boundary.TutorialGroupManagementUI` | the menus built in `TutorialGroupManagementSubsystem` |
| `control.TutorialGroupAdministration` | `TutorialGroupAdministration` |
| `boundary.TutorialGroupAdministrationUI` | `TutorialGroupAdministration` methods, plus the shared prompts `get_programme`, `get_tutorial_group`, `get_student`, `show_student_list`, `read_count` |
| `control.TutorialGroupStudentManagement` | `TutorialGroupStudentManagement` |
| `boundary.TutorialGroupStudentManagementUI` | `TutorialGroupStudentManagement` methods and `next_student` |
| `control.TutorialGroupManagementReport` | `TutorialGroupManagementReport` |
| `boundary.TutorialGroupManagementReportUI` | `TutorialGroupManagementReport` methods and `report_row` |

## Teaching Assignment Subsystem: `tas.rs`

| Java | Rust |
|---|---|
| `control.TeachingAssignmentSubsystem` | `TeachingAssignmentSubsystem` |
| `boundary.TeachingAssignmentUI` | the menus built in `TeachingAssignmentSubsystem` |
| `control.TutorManagement` | `TutorManagement` |
| `boundary.TutorManagementUI` | `TutorManagement` methods and `display_filter_tutor` |
| `control.CourseTutorManagement` | `CourseTutorManagement` |
| `boundary.CourseTutorManagementUI` | `CourseTutorManagement` methods |
| `control.TeachingAssignmentReport` | `TeachingAssignmentReport` |
| `boundary.TeachingAssignmentReportUI` | `TeachingAssignmentReport` methods |

## JDK classes the output depends on: `java/`

| Java | Rust |
|---|---|
| `System.out.print`/`println`, flushing | `java/io.rs` `print`, `println`, `flush` |
| `java.util.Scanner.nextLine` on `System.in` | `java/io.rs` `Scanner`, private to `ask` |
| `java.nio.file.Files`, `System.getenv("UMS_DATA")` | `java/file.rs` |
| nothing | `java/io.rs` `FrontEnd`, `ui.rs` `Show`, `Question` and `Kind`, `choices.rs` and `records.rs`, for the [full-screen interface](tui/README.md) |
| uncaught exception in `main` | `java/mod.rs` `crash`, `npe` |
| `Double.toString`, `String.valueOf(double)` | `java/num.rs` `double_to_string` |
| `String.format("%.Nf")` | `java/num.rs` `fixed` |
| `Integer.parseInt`, `Double.parseDouble` | `java/num.rs` `parse_int`, `parse_double` |
| `Character.digit` | `java/num.rs` `java_digit` |
| `String.trim`, `toUpperCase`, `toLowerCase`, `equalsIgnoreCase`, `split`, `length`, `substring`, `%-Ns` | `java/text.rs` `trim`, `upper`, `lower`, `eq_ignore_case`, `split`, `jlen`, `substring`, `left`, `right` |
| `java.time.LocalDate` | `java/date.rs` `LocalDate` (`now` honours `UMS_TODAY`) |
