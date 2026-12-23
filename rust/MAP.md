# Map: Java to Rust

Where each Java class in [`../src`](../src) lives in the port. Paths are relative to `rust/app/src/`. The Rust doc comments name the Java method they port (``/// `UI.confirmUI(s)`.``), so `grep -rn 'methodName' rust/app/src` finds a method.

The original splits each feature into a `control` class and a `boundary` (UI) class. The port puts each subsystem's control and boundary classes in one file. Where a UI class only prints and reads, its methods became methods or free functions next to the control code that calls them.

## Entry point

| Java | Rust |
|---|---|
| `tester.Tester` | `lib.rs` `run()`, which `main.rs` calls: builds the lists, as `Tester.main` does |
| `control.UniSystem` | `lib.rs` `run()`: creates the four subsystems, runs the top menu and refills the combined lists after PCS |
| `control.CodeReferences` | `code_references.rs` `CodeReferences` |
| `boundary.UniSystemUI` | `lib.rs` `run()`: the top `ui::Menu` |

## `adt`

| Java | Rust |
|---|---|
| `DoublyLinkedList` | `java/list.rs` `DList` (arena of nodes, see DECISIONS D-6) |
| `ArrayList` | `java/list.rs` `AList` |
| `LinkedQueue` | `java/list.rs` `Queue` |
| `ListInterface`, `QueueInterface` | not ported: the Rust types have the methods directly |
| element `equals`/`toString`/`compareTo` | `java/list.rs` trait `JObj` (`jeq`, `jstr`, `jcmp`) |

## `entity`

All in `entity.rs`. Each is `R<T>` (`Rc<RefCell<T>>`) with a `JObj` impl.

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

All in `dao.rs`, one function per initializer.

| Java | Rust |
|---|---|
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
| `Input` | `java/io.rs` `next_line` |

## Student Registration Management Subsystem: `srms.rs`

| Java | Rust |
|---|---|
| `control.StudentRegistrationManagementSubsystem` | `StudentRegistrationManagementSubsystem` (input lists in `SrmsData`) |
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
| `control.TeachingAssignmentSubsystem` | `TeachingAssignmentSubsystem` (input lists in `TasData`) |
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
| `java.util.Scanner.nextLine` on `System.in` | `java/io.rs` `Scanner`, private to `next_line` |
| nothing | `java/io.rs` `FrontEnd` and `records.rs`, for the [full-screen interface](tui/README.md) |
| uncaught exception in `main` | `java/mod.rs` `crash`, `npe` |
| `Double.toString`, `String.valueOf(double)` | `java/num.rs` `double_to_string` |
| `String.format("%.Nf")` | `java/num.rs` `fixed` |
| `Integer.parseInt`, `Double.parseDouble` | `java/num.rs` `parse_int`, `parse_double` |
| `Character.digit` | `java/num.rs` `java_digit` |
| `String.trim`, `toUpperCase`, `toLowerCase`, `equalsIgnoreCase`, `split`, `length`, `substring`, `%-Ns` | `java/text.rs` `trim`, `upper`, `lower`, `eq_ignore_case`, `split`, `jlen`, `substring`, `left`, `right` |
| `java.time.LocalDate` | `java/date.rs` `LocalDate` (`now` honours `UMS_TODAY`) |
