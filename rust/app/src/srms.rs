//! Student Registration Management Subsystem: the original
//! `StudentRegistrationManagementSubsystem`, `StudentManagement`,
//! `StudentCoursesManagement`, `StudentRegistrationManagementReport` and
//! their boundary classes.

use crate::entity::{
    Course, Filter, Programme, ProgrammeCourseAssociation, Registrant, Student,
    StudentCourseAssociation, R,
};
use crate::java::num::{fixed, parse_double};
use crate::java::text::{jlen, left, lower, right, split, trim, upper};
use crate::java::{crash, npe, print, println, AList, DList, LocalDate, Queue, Scanner};
use crate::ui::{self, Menu};

fn student_header() -> String {
    format!(
        "| {} | {} | {} | {} |",
        left("Student Name", 20),
        left("Student ID", 10),
        left("Programme", 10),
        left("Registration Date", 20)
    )
}

/// `name.matches("^[a-zA-Z ]+$") && name.length() < 25`.
fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') && jlen(name) < 25
}

/// Java `int` division, which throws on a zero divisor.
pub fn idiv(a: i32, b: i32) -> i32 {
    if b == 0 {
        crash("java.lang.ArithmeticException: / by zero");
    }
    a.wrapping_div(b)
}

// ======================================================= StudentManagementUI

struct StudentManagementUi {
    menu: Menu,
    scanner: Scanner,
    sub_menu1: Menu,
    sub_menu2: Menu,
    sub_menu3: Menu,
}

impl StudentManagementUi {
    fn new() -> Self {
        Self {
            menu: Menu::of(
                "Student Registration Management | Student Management",
                &["Registration", "About Student", "Blacklist", "Exit"],
            ),
            scanner: Scanner::new(),
            sub_menu1: Menu::of(
                "Student Registration Management | Student Management | Registration",
                &[
                    "Add New Registrant",
                    "Add New Student From Registrant Queue",
                    "Add New Student Manually",
                    "Rejected Registrant",
                    "Set Registration Status",
                    "Exit",
                ],
            ),
            sub_menu2: Menu::of(
                "Student Registration Management | Student Management | About Student",
                &["Show Student List", "Amend Student Details", "Exit"],
            ),
            sub_menu3: Menu::of(
                "Student Registration Management | Student Management | Blacklist",
                &[
                    "Show Blacklist",
                    "Add Student to Blacklist",
                    "Remove Student from Blacklist",
                    "Remove Student",
                    "Exit",
                ],
            ),
        }
    }

    /// Prompt for "retry or quit"; returns `true` to retry.
    fn retry(&mut self) -> bool {
        print("Press 'R' to retry or ELSE to quit: ");
        let decision = upper(&trim(&self.scanner.next_line()));
        decision == "R"
    }

    fn input_registrant_details(
        &mut self,
        programme_list: &DList<R<Programme>>,
    ) -> Option<Registrant> {
        self.scanner = Scanner::new();
        println("= Registrant Details =");
        let name = loop {
            print("Registrant Name  : ");
            let name = upper(&self.scanner.next_line());
            if valid_name(&name) {
                break name;
            }
            ui::message("Invalid name format.");
            if !self.retry() {
                return None;
            }
        };
        let email = loop {
            print("Registrant Email : ");
            let email = trim(&self.scanner.next_line());
            if crate::java::text::is_email(&email) {
                break email;
            }
            ui::message("Invalid email format.");
            if !self.retry() {
                return None;
            }
        };
        println("\nProgramme List   :");
        for e in programme_list.iter() {
            let e = e.borrow();
            println(&format!("- {}: {}", e.programme_id, e.programme_name));
        }
        let chosen_program = loop {
            print("Chosen Program ID: ");
            let chosen = upper(&trim(&self.scanner.next_line()));
            let valid = programme_list
                .iter()
                .any(|e| e.borrow().programme_id == chosen);
            if valid {
                break chosen;
            }
            ui::message("Invalid program.");
            if !self.retry() {
                return None;
            }
        };
        let gender = loop {
            print("\nGender (M/F)     : ");
            let gender = upper(&trim(&self.scanner.next_line()));
            if gender == "M" || gender == "F" {
                break gender;
            }
            ui::message("Invalid gender.");
            if !self.retry() {
                return None;
            }
        };
        let high_school_result = loop {
            print("High School CGPA : ");
            match parse_double(&self.scanner.next_line()) {
                Ok(v) => {
                    if (0.0..=4.0).contains(&v) {
                        break v;
                    }
                    println("Invalid CGPA.");
                }
                Err(_) => println("Invalid input. Please enter a valid number."),
            }
            if !self.retry() {
                return None;
            }
        };
        let registration_date = LocalDate::now();
        print("Registration Fee Paid  (Y/Else): ");
        let yes = upper(&trim(&self.scanner.next_line()));
        let regis_fee_status = yes == "Y";
        Some(Registrant::new(
            &name,
            &email,
            &chosen_program,
            registration_date,
            &gender,
            high_school_result,
            regis_fee_status,
        ))
    }

    fn approve_registrant(&mut self, registrant: &R<Registrant>) -> Option<R<Student>> {
        ui::next_slide();
        println(&registrant.borrow().details());
        print("Appove registrant? (Y/Else): ");
        let confirm = upper(&trim(&self.scanner.next_line()));
        ui::next_slide();
        if confirm == "Y" {
            let new_student = Student::from_registrant(&registrant.borrow());
            println(&new_student.borrow().details());
            ui::message("Registrant Approved.");
            Some(new_student)
        } else {
            ui::message("Registrant Rejected.");
            None
        }
    }

    fn next_student(&mut self) -> bool {
        print("Continue? (Y/Else): ");
        self.scanner = Scanner::new();
        let confirm = upper(&trim(&self.scanner.next_line()));
        confirm == "Y"
    }

    fn print_table(title: &str, body: &str) {
        println(title);
        println("=========================================================================");
        println(&student_header());
        println("=========================================================================");
        print(body);
        println("=========================================================================");
    }

    fn show_student_list(&mut self, student_list: &DList<R<Student>>) {
        let sorted: AList<R<Student>> = AList::new();
        for i in 0..student_list.size() {
            sorted.add_opt(student_list.get(i));
        }
        loop {
            sorted.sort();
            println("*Sorted by registered date*");
            println("[1]All\n[2]Recent Ten(10)\n[3]Oldest Ten(10)\n[4]Fail Registration Fee Payment\n[5]Fail Tuition Fee Payment\n[Else]Exit");
            print("Enter your selection: ");
            let select = self.scanner.next_line();
            match select.as_str() {
                "1" => {
                    ui::next_slide();
                    sorted.sort();
                    Self::print_table("All Students:", &sorted.to_jstring());
                }
                "2" => {
                    ui::next_slide();
                    sorted.reverse();
                    let top: DList<Option<R<Student>>> = DList::new();
                    for i in 0..10 {
                        top.add(sorted.get(i));
                    }
                    Self::print_table("Recent Ten Students:", &top.to_jstring());
                }
                "3" => {
                    ui::next_slide();
                    sorted.sort();
                    let bottom: DList<Option<R<Student>>> = DList::new();
                    for i in 0..10 {
                        bottom.add(sorted.get(i));
                    }
                    Self::print_table("Oldest Ten Students:", &bottom.to_jstring());
                }
                "4" => {
                    ui::next_slide();
                    sorted.sort();
                    let unpaid: DList<R<Student>> = DList::new();
                    for e in student_list.iter() {
                        if !e.borrow().reg.regis_fee_status {
                            unpaid.add(e);
                        }
                    }
                    if unpaid.is_empty() {
                        ui::message("Nothing.");
                        println("");
                    } else {
                        Self::print_table(
                            "Students who Fail Registration Fee Payment:",
                            &unpaid.to_jstring(),
                        );
                    }
                }
                "5" => {
                    ui::next_slide();
                    sorted.sort();
                    let unpaid: DList<R<Student>> = DList::new();
                    for e in sorted.items() {
                        let Some(e) = e else {
                            npe("Cannot invoke \"entity.Student.getTuitionFeeStatus()\" because \"e\" is null");
                        };
                        if !e.borrow().tuition_fee_status {
                            unpaid.add(e);
                        }
                    }
                    if unpaid.is_empty() {
                        ui::message("Nothing.");
                        println("");
                    } else {
                        Self::print_table(
                            "Students who Fail Tuition Fee Payment:",
                            &unpaid.to_jstring(),
                        );
                    }
                }
                _ => return,
            }
        }
    }

    fn set_to_reject(&mut self, regis_status: bool) -> bool {
        self.scanner = Scanner::new();
        Self::show_regis_status(regis_status);
        print("Switch registration status? (Y/Else): ");
        let new_status = upper(&trim(&self.scanner.next_line()));
        if new_status == "Y" {
            !regis_status
        } else {
            regis_status
        }
    }

    fn show_regis_status(regis_status: bool) {
        if regis_status {
            ui::message("Registration now is open.");
        } else {
            ui::message("Registration now is close.");
        }
    }

    fn get_student(&mut self, student_list: &DList<R<Student>>) -> Option<R<Student>> {
        let mut s = None;
        print("Enter student ID: ");
        let student_id = upper(&trim(&self.scanner.next_line()));
        if !student_list.is_empty() {
            for e in student_list.iter() {
                if e.borrow().student_id == student_id {
                    s = Some(e);
                }
            }
        }
        s
    }

    fn confirm_change(&mut self, original: &str, new: &str) -> bool {
        ui::next_slide();
        println(&format!("Original: {original}"));
        println(&format!("New     : {new}"));
        print("Confirm modification? (Y/Else): ");
        upper(&trim(&self.scanner.next_line())) == "Y"
    }

    fn switch_status(&mut self, label: &str, paid: bool) -> bool {
        ui::next_slide();
        let paid = if paid { "Paid" } else { "Unpaid" };
        println(&format!("{label}: {paid}"));
        print("Switch this payment status? (Y/Else): ");
        upper(&trim(&self.scanner.next_line())) == "Y"
    }

    fn amend_student_details(&mut self, s: &R<Student>) -> bool {
        let mut edited = false;
        let mut exit = false;
        while !exit {
            ui::next_slide();
            println(&s.borrow().details());
            println("*Select edit section*");
            println("[1]Personal Information\n[2]Fee Payment Status\n[Else]Exit");
            print("Enter your selection: ");
            let select1 = self.scanner.next_line();
            ui::next_slide();
            match select1.as_str() {
                "1" => {
                    println("[1]Name\n[2]Email\n[Else]Back");
                    print("Enter your selection: ");
                    let select2 = self.scanner.next_line();
                    match select2.as_str() {
                        "1" => {
                            ui::next_slide();
                            println(&format!("Original Name: {}", s.borrow().reg.name));
                            let new_name = loop {
                                print("Enter new name for student: ");
                                let n = upper(&self.scanner.next_line());
                                if valid_name(&n) {
                                    break n;
                                }
                                ui::message("Invalid name format.");
                                if !self.retry() {
                                    return false;
                                }
                            };
                            let original = s.borrow().reg.name.clone();
                            if self.confirm_change(&original, &new_name) {
                                s.borrow_mut().reg.name = new_name;
                                edited = true;
                            }
                            exit = true;
                        }
                        "2" => {
                            ui::next_slide();
                            println(&format!("Original Email: {}", s.borrow().reg.email));
                            let new_email = loop {
                                print("Enter new email for student: ");
                                let e = trim(&self.scanner.next_line());
                                if crate::java::text::is_email(&e) {
                                    break e;
                                }
                                ui::message("Invalid email format.");
                                if !self.retry() {
                                    return false;
                                }
                            };
                            let original = s.borrow().reg.email.clone();
                            if self.confirm_change(&original, &new_email) {
                                s.borrow_mut().reg.email = new_email;
                                edited = true;
                            }
                            exit = true;
                        }
                        _ => {}
                    }
                }
                "2" => {
                    println("[1]Registration Fee Payment Status\n[2]Tuition Fee Payment Status\n[Else]Back");
                    print("Enter your selection: ");
                    let select2 = self.scanner.next_line();
                    match select2.as_str() {
                        "1" => {
                            let paid = s.borrow().reg.regis_fee_status;
                            if self.switch_status("Registration Fee Payment Status", paid) {
                                s.borrow_mut().reg.regis_fee_status = !paid;
                                edited = true;
                            }
                            exit = true;
                        }
                        "2" => {
                            let paid = s.borrow().tuition_fee_status;
                            if self.switch_status("Tuition Fee Payment Status", paid) {
                                s.borrow_mut().tuition_fee_status = !paid;
                                edited = true;
                            }
                            exit = true;
                        }
                        _ => {}
                    }
                }
                _ => exit = true,
            }
        }
        edited
    }

    fn show_black_list(black_list: &DList<R<Student>>) {
        ui::next_slide();
        black_list.sort();
        println("=========================================================================");
        println(&student_header());
        print(&black_list.to_jstring());
        println("=========================================================================");
        ui::press_to_cont();
    }

    fn add_to_black_list(&mut self, student_list: &DList<R<Student>>) -> Option<R<Student>> {
        let mut black_list_student = None;
        student_list.sort();
        let mut potential = false;
        let list1: DList<R<Student>> = DList::new();
        for e in student_list.iter() {
            let (paid, due) = {
                let s = e.borrow();
                (s.reg.regis_fee_status, s.reg.regis_fee_due_date)
            };
            if !paid && due.is_before(LocalDate::now()) {
                list1.add(e);
            }
        }
        if list1.is_empty() {
            ui::message("No student fail to pay registration fee.");
        } else {
            Self::print_table("Fail to pay registration fee: ", &list1.to_jstring());
            potential = true;
        }
        let list2: DList<R<Student>> = DList::new();
        for e in student_list.iter() {
            let (paid, due) = {
                let s = e.borrow();
                (s.tuition_fee_status, s.tuition_fee_due_date)
            };
            if !paid {
                let Some(due) = due else {
                    npe("Cannot invoke \"java.time.LocalDate.isBefore(java.time.chrono.ChronoLocalDate)\" because the return value of \"entity.Student.getTuitionFeeDueDate()\" is null");
                };
                if due.is_before(LocalDate::now()) {
                    list2.add(e);
                }
            }
        }
        if list2.is_empty() {
            ui::message("No student fail to pay tuition fee.");
        } else {
            Self::print_table("Fail to pay tuition fee: ", &list2.to_jstring());
            potential = true;
        }
        if potential {
            let combined = DList::combine(&list1, &list2);
            println("\n*Search for adding to blacklist*");
            black_list_student = self.get_student(&combined);
        } else {
            ui::press_to_cont();
        }
        black_list_student
    }

    fn show_rejected_registrant(rejected_list: &DList<R<Registrant>>) {
        ui::next_slide();
        rejected_list.sort();
        let bar =
            "===================================================================================";
        println(bar);
        println(&format!(
            "| {} | {} | {} | {} |",
            left("Registrant Name", 20),
            left("Email", 20),
            left("Programme", 10),
            left("Registration Date", 20)
        ));
        println(bar);
        print(&rejected_list.to_jstring());
        println(bar);
        ui::press_to_cont();
    }
}

// ======================================================= StudentManagement

struct StudentManagement {
    ui: StudentManagementUi,
    registrant_queue: Queue<R<Registrant>>,
    student_list: DList<R<Student>>,
    rejected_list: DList<R<Registrant>>,
    black_list: DList<R<Student>>,
    removed_list: DList<R<Student>>,
    programme_list: DList<R<Programme>>,
    regis_status: bool,
}

impl StudentManagement {
    fn run(&mut self) {
        loop {
            match self.ui.menu.display_and_get_choice() {
                1 => self.registration(),
                2 => self.about_student(),
                3 => self.black_list_menu(),
                4 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn registration(&mut self) {
        loop {
            match self.ui.sub_menu1.display_and_get_choice() {
                1 => self.add_new_registrant(),
                2 => self.add_new_student(false),
                3 => self.add_new_student(true),
                4 => self.show_rejected_registrant(),
                5 => self.regis_status = self.ui.set_to_reject(self.regis_status),
                6 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn add_new_registrant(&mut self) {
        ui::next_slide();
        if self.regis_status {
            match self.ui.input_registrant_details(&self.programme_list) {
                None => ui::message("Invalid new registrant."),
                Some(new) => {
                    ui::next_slide();
                    if ui::confirm_ui(&new.details()) {
                        self.registrant_queue.enqueue(crate::entity::r(new));
                    } else {
                        ui::message("Add new registrant cancelled.");
                    }
                }
            }
        } else {
            StudentManagementUi::show_regis_status(self.regis_status);
        }
    }

    fn add_new_student(&mut self, manual: bool) {
        if manual {
            ui::next_slide();
            match self.ui.input_registrant_details(&self.programme_list) {
                None => ui::message("Invalid new registrant."),
                Some(new) => {
                    ui::next_slide();
                    if ui::confirm_ui(&new.details()) {
                        let student = Student::from_registrant(&new);
                        ui::next_slide();
                        print(&student.borrow().details());
                        self.student_list.add(student);
                    } else {
                        ui::message("Add new student cancelled.");
                    }
                }
            }
        } else {
            loop {
                match self.registrant_queue.dequeue() {
                    Some(coming) => match self.ui.approve_registrant(&coming) {
                        Some(s) => {
                            self.student_list.add(s);
                        }
                        None => {
                            self.rejected_list.add(coming);
                        }
                    },
                    None => {
                        ui::message("No registrant in the system.");
                        break;
                    }
                }
                if !self.ui.next_student() {
                    break;
                }
            }
        }
    }

    fn show_rejected_registrant(&mut self) {
        if self.rejected_list.is_empty() {
            ui::message("No rejected registrant in the system.");
        } else {
            StudentManagementUi::show_rejected_registrant(&self.rejected_list);
        }
    }

    fn about_student(&mut self) {
        loop {
            match self.ui.sub_menu2.display_and_get_choice() {
                1 => {
                    if self.student_list.is_empty() {
                        ui::message("No student in the system.");
                    } else {
                        self.ui.show_student_list(&self.student_list);
                    }
                    ui::exit();
                }
                2 => self.amend_student_details(),
                3 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn amend_student_details(&mut self) {
        match self.ui.get_student(&self.student_list) {
            Some(s) => {
                if self.ui.amend_student_details(&s) {
                    ui::message("Student amend successful.");
                } else {
                    ui::message("Student amend cancelled.");
                }
            }
            None => ui::message("Student ID not found."),
        }
    }

    fn black_list_menu(&mut self) {
        loop {
            match self.ui.sub_menu3.display_and_get_choice() {
                1 => {
                    if self.black_list.is_empty() {
                        ui::message("No student in blacklist.");
                    } else {
                        StudentManagementUi::show_black_list(&self.black_list);
                    }
                }
                2 => self.add_to_black_list(),
                3 => {
                    self.move_from_black_list(&self.student_list.clone(), "Student move cancelled.")
                }
                4 => self
                    .move_from_black_list(&self.removed_list.clone(), "Student remove cancelled."),
                5 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn add_to_black_list(&mut self) {
        ui::next_slide();
        match self.ui.add_to_black_list(&self.student_list) {
            Some(s) => {
                ui::next_slide();
                let details = s.borrow().details();
                if ui::confirm_ui(&details) {
                    self.black_list.add(s.clone());
                    self.student_list.remove(self.student_list.position_of(&s));
                } else {
                    ui::message("Add student to blacklist cancelled.");
                }
            }
            None => ui::message("Student ID not found."),
        }
    }

    /// `removeFromBlackList()` (to `studentList`) and `removeStudent()`
    /// (to `removedList`) share their shape.
    fn move_from_black_list(&mut self, target: &DList<R<Student>>, cancelled: &str) {
        if self.black_list.is_empty() {
            ui::message("No student in blacklist.");
            return;
        }
        match self.ui.get_student(&self.black_list) {
            Some(s) => {
                ui::next_slide();
                let details = s.borrow().details();
                if ui::confirm_ui(&details) {
                    target.add(s.clone());
                    self.black_list.remove(self.black_list.position_of(&s));
                } else {
                    ui::message(cancelled);
                }
            }
            None => ui::message("Student ID not found."),
        }
    }
}

// ======================================================= StudentCoursesManagementUI

struct StudentCoursesManagementUi {
    menu: Menu,
    scanner: Scanner,
}

impl StudentCoursesManagementUi {
    fn get_student(&mut self, student_list: &DList<R<Student>>) -> Option<R<Student>> {
        self.scanner = Scanner::new();
        let mut s = None;
        print("Enter student ID: ");
        let student_id = upper(&trim(&self.scanner.next_line()));
        if !student_list.is_empty() {
            for e in student_list.iter() {
                if e.borrow().student_id == student_id {
                    s = Some(e);
                }
            }
        }
        s
    }

    fn show_applicable_courses(
        student: &R<Student>,
        main_courses: &DList<String>,
        elective_courses: &DList<String>,
        fee: f64,
    ) {
        println("= Applicable Courses =");
        println(&format!(
            "Programme   : {}",
            student.borrow().reg.chosen_programme
        ));
        println(&format!("Student ID  : {}", student.borrow().student_id));
        println("\nMain Courses:");
        if main_courses.is_empty() {
            println("No main courses available.");
        } else {
            for c in main_courses.iter() {
                println(&format!("- {c}"));
            }
        }
        println(&format!("Tuition Fee : ${}", fixed(fee, 2)));
        println("\nElective Courses:");
        if elective_courses.is_empty() {
            println("No elective courses available.");
        } else {
            for c in elective_courses.iter() {
                println(&format!("- {c}"));
            }
        }
    }

    fn get_number_of_e_courses(&mut self, elective_courses: &DList<String>) -> i32 {
        print("Enter the number of elective courses you want to select: ");
        while !self.scanner.has_next_int() {
            ui::message("Please enter a valid number.");
            self.scanner.next();
        }
        let n = self.scanner.next_int();
        if n <= 0 || n > elective_courses.size() {
            println(&format!(
                "Please enter a number between 1 and {}.",
                elective_courses.size()
            ));
        }
        n
    }

    fn select_e_courses(&mut self, elective: &DList<String>, selected: &DList<String>) {
        print("Enter course code: ");
        let mut code = upper(&trim(&self.scanner.next()));
        while !elective.contains(&code) || selected.contains(&format!("{code} elective")) {
            if elective.contains(&code) {
                println("You have already selected this course. Please select another one.");
            } else {
                println("Invalid course code. Please select from the available elective courses.");
            }
            print("Enter course code: ");
            code = upper(&trim(&self.scanner.next()));
        }
        selected.add(format!("{code} elective"));
    }

    fn show_selected_courses(student: &R<Student>, selected: &DList<String>, fee: f64) -> bool {
        let mut formatted = String::new();
        for c in selected.iter() {
            formatted.push_str(&format!("- {c}\n"));
        }
        let s = student.borrow();
        let message = format!(
            "\n[Student Enrollment Summary]\nProgramme        : {}\nStudent ID       : {}\nTotal Tuition Fee: ${}\nSelected Courses :\n{formatted}",
            s.reg.chosen_programme,
            s.student_id,
            fixed(fee, 2)
        );
        drop(s);
        ui::confirm_ui(&message)
    }

    fn display_enrolled_courses(enrolled: &DList<R<StudentCourseAssociation>>) {
        println("= Enrolled Courses =");
        if enrolled.is_empty() {
            println("No courses enrolled.");
        } else {
            for i in 0..enrolled.size() {
                let Some(c) = enrolled.get(i) else {
                    npe("Cannot invoke \"entity.StudentCourseAssociation.getCourseCode()\" because \"course\" is null");
                };
                let c = c.borrow();
                println(&format!("- {} {}", c.course_code, c.course_type));
            }
        }
    }

    fn select_courses_to_remove(
        &mut self,
        enrolled: &DList<R<StudentCourseAssociation>>,
    ) -> Option<String> {
        print("Enter the course code to remove (0 to remove all): ");
        let option = upper(&trim(&self.scanner.next_line()));
        for e in enrolled.iter() {
            if e.borrow().course_code == option {
                return Some(option);
            } else if option == "0" {
                return Some("0".to_string());
            }
        }
        None
    }

    fn display_courses_to_remove(student_id: &str, courses: &DList<String>) {
        println(&format!("Removing Courses for Student ID: {student_id}"));
        for c in courses.iter() {
            println(&format!("- {c}"));
        }
    }

    fn confirm_removal(&mut self) -> bool {
        print("Confirm removal? (Y/Else): ");
        upper(&trim(&self.scanner.next())) == "Y"
    }

    fn display_registered_courses(
        student: &R<Student>,
        registered: &DList<R<StudentCourseAssociation>>,
    ) {
        println(&format!(
            "Registered Courses for Student ID: {}",
            student.borrow().student_id
        ));
        for e in registered.iter() {
            let e = e.borrow();
            println(&format!("- Course Code: {}", e.course_code));
            println(&format!("  Course Type: {}", e.course_type));
        }
    }

    fn get_filter(&mut self) -> Filter {
        let programme_filter = DList::new();
        let course_filter = DList::new();
        self.scanner = Scanner::new();
        println("Set Filters or Criteria: ");
        loop {
            print("Enter programme code (or 0 to finish): ");
            let code = upper(&trim(&self.scanner.next()));
            if code == "0" {
                break;
            }
            programme_filter.add(code);
        }
        let min_fee = loop {
            print("Enter minimum fee (or 0/- for no minimum): ");
            if self.scanner.has_next_double() {
                break self.scanner.next_double();
            }
            ui::message("Invalid input, please enter a valid number for minimum fee.");
            self.scanner.next();
        };
        let max_fee = loop {
            print("Enter maximum fee (or 0/- for no maximum): ");
            if self.scanner.has_next_double() {
                break self.scanner.next_double();
            }
            ui::message("Invalid input, please enter a valid number for maximum fee.");
            self.scanner.next();
        };
        self.scanner = Scanner::new();
        print("Enter payment status ([1]paid, [2]unpaid, [Else]no filter): ");
        let payment = trim(&lower(&self.scanner.next()));
        print("Enter course codes (separated by commas, no spaces) to filter: ");
        let courses = split(&upper(&trim(&self.scanner.next())), ",");
        for c in courses {
            course_filter.add(c);
        }
        Filter {
            programme_filter,
            min_fee_filter: min_fee,
            max_fee_filter: max_fee,
            payment_status_filter: payment,
            course_filter: Some(course_filter),
        }
    }

    fn display_filter_student(
        filter_student_course: &DList<R<StudentCourseAssociation>>,
        filter_students: &DList<R<Student>>,
        filter_course: &DList<String>,
    ) {
        for s in filter_course.iter() {
            let price = Self::current_price(filter_student_course, &s);
            if price == -1.0 {
                println("");
                ui::message(&format!("No record in course {s}.\n\n"));
                continue;
            }
            let bar =
                "=============================================================================";
            println(&format!("Course {s}(${}) :", fixed(price, 2)));
            println(bar);
            println(
                "| Student ID | Name                      | Programme | Tuition Fee | Status |",
            );
            println(bar);
            for student in filter_students.iter() {
                if Self::student_has_course(filter_student_course, &student, &s) {
                    let st = student.borrow();
                    println(&format!(
                        "| {} | {} | {} | {} | {} |",
                        left(&st.student_id, 10),
                        left(&st.reg.name, 25),
                        left(&st.reg.chosen_programme, 9),
                        left(&fixed(st.tuition_fee, 2), 11),
                        left(
                            if st.tuition_fee_status {
                                "Paid"
                            } else {
                                "Unpaid"
                            },
                            6
                        )
                    ));
                }
            }
            println(bar);
        }
    }

    fn current_price(list: &DList<R<StudentCourseAssociation>>, code: &str) -> f64 {
        for e in list.iter() {
            if e.borrow().course_code == code {
                return e.borrow().price;
            }
        }
        -1.0
    }

    fn student_has_course(
        list: &DList<R<StudentCourseAssociation>>,
        student: &R<Student>,
        code: &str,
    ) -> bool {
        let id = student.borrow().student_id.clone();
        list.iter().any(|e| {
            let e = e.borrow();
            e.student_id == id && e.course_code == code
        })
    }

    fn show_student_course_history(history: &DList<R<StudentCourseAssociation>>) {
        ui::next_slide();
        history.sort();
        let bar = "==============================================================================================";
        println(bar);
        println(&format!(
            "| {} | {} | {} | {} | {} | {} |",
            left("Student ID", 10),
            left("Course Code", 15),
            left("Type", 10),
            left("Price", 10),
            left("Register Date", 15),
            left("Removed Date", 15)
        ));
        println(bar);
        print(&history.to_jstring());
        println(bar);
        ui::press_to_cont();
    }
}

// ======================================================= StudentCoursesManagement

struct StudentCoursesManagement {
    ui: StudentCoursesManagementUi,
    student_list: DList<R<Student>>,
    course_list: DList<R<Course>>,
    student_course_list: DList<R<StudentCourseAssociation>>,
    student_course_history: DList<R<StudentCourseAssociation>>,
    programme_course_list: DList<R<ProgrammeCourseAssociation>>,
}

fn first_part(s: &str) -> String {
    split(s, " ").first().cloned().unwrap_or_else(|| {
        crash("java.lang.ArrayIndexOutOfBoundsException: Index 0 out of bounds for length 0")
    })
}

impl StudentCoursesManagement {
    fn run(&mut self) {
        loop {
            match self.ui.menu.display_and_get_choice() {
                1 => self.course_application(),
                2 => self.remove_student_course(),
                3 => self.search_student_course(),
                4 => self.list_student_course(),
                5 => {
                    if self.student_course_history.is_empty() {
                        ui::message("No student course history in the system.");
                    } else {
                        StudentCoursesManagementUi::show_student_course_history(
                            &self.student_course_history,
                        );
                    }
                }
                6 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn course_application(&mut self) {
        let selected = self.ui.get_student(&self.student_list);
        ui::next_slide();
        let Some(student) = selected else {
            ui::message("Student not found.");
            return;
        };
        if student.borrow().tuition_fee != 0.0 {
            ui::message("Student already registered for courses, any addition are not allowed.");
            return;
        }
        match self.select_course(&student) {
            Some(applied) => {
                for s in applied.iter() {
                    let parts = split(&s, " ");
                    let Some(code) = parts.first() else {
                        crash("java.lang.ArrayIndexOutOfBoundsException: Index 0 out of bounds for length 0");
                    };
                    let Some(kind) = parts.get(1) else {
                        crash(&format!(
                            "java.lang.ArrayIndexOutOfBoundsException: Index 1 out of bounds for length {}",
                            parts.len()
                        ));
                    };
                    let price = self.get_current_price(code);
                    let id = student.borrow().student_id.clone();
                    self.student_course_list
                        .add(StudentCourseAssociation::new(&id, code, kind, price));
                }
            }
            None => ui::message("Student course registration cancelled."),
        }
    }

    fn get_current_price(&self, code: &str) -> f64 {
        let mut price = 0.0;
        for c in self.course_list.iter() {
            if c.borrow().course_code == code {
                price = c.borrow().price;
            }
        }
        price
    }

    fn select_course(&mut self, student: &R<Student>) -> Option<DList<String>> {
        let mut fee = 0.0;
        let main_courses = DList::new();
        let elective_courses = DList::new();
        let selected = DList::new();
        let programme = student.borrow().reg.chosen_programme.clone();
        for e in self.programme_course_list.iter() {
            let (pid, code) = {
                let e = e.borrow();
                (e.programme_id.clone(), e.course_code.clone())
            };
            if pid == programme {
                for c in self.course_list.iter() {
                    let c = c.borrow();
                    if c.course_code == code {
                        let kind = lower(&trim(&c.course_type));
                        if kind == "main" {
                            main_courses.add(code.clone());
                            selected.add(format!("{code} main"));
                            fee += c.price;
                        } else if kind == "elective" {
                            elective_courses.add(code.clone());
                        }
                    }
                }
            }
        }
        StudentCoursesManagementUi::show_applicable_courses(
            student,
            &main_courses,
            &elective_courses,
            fee,
        );
        if elective_courses.size() > 0 {
            let num = loop {
                let n = self.ui.get_number_of_e_courses(&elective_courses);
                if !(n <= 0 || n > elective_courses.size()) {
                    break n;
                }
            };
            for _ in 0..num {
                self.ui.select_e_courses(&elective_courses, &selected);
            }
            for e in self.programme_course_list.iter() {
                let (pid, code) = {
                    let e = e.borrow();
                    (e.programme_id.clone(), e.course_code.clone())
                };
                for c in self.course_list.iter() {
                    let c = c.borrow();
                    if c.course_code == code
                        && lower(&trim(&c.course_type)) == "elective"
                        && pid == programme
                    {
                        for s in selected.iter() {
                            if lower(&trim(&code)) == lower(&trim(&first_part(&s))) {
                                fee += c.price;
                            }
                        }
                    }
                }
            }
        }
        ui::next_slide();
        if fee == 0.0 {
            return None;
        }
        if StudentCoursesManagementUi::show_selected_courses(student, &selected, fee) {
            let mut s = student.borrow_mut();
            s.tuition_fee = fee;
            s.tuition_fee_status = false;
            s.tuition_fee_due_date = Some(LocalDate::now().plus_weeks(2));
            return Some(selected);
        }
        None
    }

    fn enrolled_courses(&self, student_id: &str) -> DList<R<StudentCourseAssociation>> {
        let list = DList::new();
        for e in self.student_course_list.iter() {
            if e.borrow().student_id == student_id {
                list.add(e);
            }
        }
        list
    }

    fn remove_student_course(&mut self) {
        let student = self.ui.get_student(&self.student_list);
        ui::next_slide();
        let Some(student) = student else {
            ui::message("Student not found.");
            return;
        };
        if student.borrow().tuition_fee_status {
            ui::message("Student paid tuition fee any modification are not allowed.");
            return;
        }
        let id = student.borrow().student_id.clone();
        let enrolled = self.enrolled_courses(&id);
        if enrolled.is_empty() {
            ui::message("No courses to remove.");
            return;
        }
        StudentCoursesManagementUi::display_enrolled_courses(&enrolled);
        let option = self.ui.select_courses_to_remove(&enrolled);
        ui::next_slide();
        let to_remove: DList<String> = DList::new();
        match option.as_deref() {
            Some("0") => {
                for c in enrolled.iter() {
                    to_remove.add(c.borrow().course_code.clone());
                }
            }
            Some(option) => {
                for e in enrolled.iter() {
                    if e.borrow().course_code == option {
                        to_remove.add(e.borrow().course_code.clone());
                        break;
                    }
                }
            }
            None => {
                ui::message("Invalid option, no courses removed.");
                return;
            }
        }
        StudentCoursesManagementUi::display_courses_to_remove(&id, &to_remove);
        if self.ui.confirm_removal() {
            self.remove_courses_from_student(&student, &to_remove);
            ui::message("Courses removed successfully.");
        } else {
            ui::message("Removal cancelled. No courses removed.");
        }
    }

    fn remove_courses_from_student(&mut self, student: &R<Student>, to_remove: &DList<String>) {
        let mut fee = student.borrow().tuition_fee;
        let mut due_date = Some(LocalDate::now().plus_weeks(2));
        let id = student.borrow().student_id.clone();
        for e in self.student_course_list.iter() {
            let (sid, code, price) = {
                let a = e.borrow();
                (a.student_id.clone(), a.course_code.clone(), a.price)
            };
            if sid == id && to_remove.contains(&code) {
                fee -= price;
                e.borrow_mut().removed_date = Some(LocalDate::now());
                self.student_course_history.add(e);
            }
        }
        for _ in 0..to_remove.size() {
            for e in self.student_course_list.iter() {
                if e.borrow().removed_date.is_some() {
                    self.student_course_list
                        .remove(self.student_course_list.position_of(&e));
                    break;
                }
            }
        }
        let mut s = student.borrow_mut();
        if s.tuition_fee == 0.0 {
            due_date = None;
            s.tuition_fee_status = true;
        }
        s.tuition_fee = fee;
        s.tuition_fee_due_date = due_date;
    }

    fn search_student_course(&mut self) {
        let student = self.ui.get_student(&self.student_list);
        ui::next_slide();
        let Some(student) = student else {
            ui::message("Student not found.");
            return;
        };
        let id = student.borrow().student_id.clone();
        let registered = self.enrolled_courses(&id);
        if registered.is_empty() {
            ui::message(&format!("No registered courses found for student ID: {id}"));
        } else {
            StudentCoursesManagementUi::display_registered_courses(&student, &registered);
            ui::press_to_cont();
        }
    }

    fn list_student_course(&mut self) {
        ui::next_slide();
        let filter = self.ui.get_filter();
        let mut filter_student = self.pass_programme_filter(&filter.programme_filter);
        filter_student = Self::pass_tuition_fee_filter(
            filter_student,
            filter.min_fee_filter,
            filter.max_fee_filter,
        );
        filter_student =
            Self::pass_payment_status_filter(filter_student, &filter.payment_status_filter);
        let filter_course = self.pass_course_filter(filter.course_filter.as_ref());
        let filter_student_course = self.generate_filter(&filter_student, &filter_course);
        ui::next_slide();
        if filter_student_course.is_empty() {
            ui::message("Nothing filter out.");
        } else {
            StudentCoursesManagementUi::display_filter_student(
                &filter_student_course,
                &filter_student,
                &filter_course,
            );
        }
    }

    fn pass_programme_filter(&self, programme_filter: &DList<String>) -> DList<R<Student>> {
        let list = DList::new();
        if programme_filter.is_empty() {
            for s in self.student_list.iter() {
                list.add(s);
            }
        } else {
            for p in programme_filter.iter() {
                for s in self.student_list.iter() {
                    if s.borrow().reg.chosen_programme == p {
                        list.add(s);
                    }
                }
            }
        }
        list
    }

    fn pass_tuition_fee_filter(list: DList<R<Student>>, min: f64, max: f64) -> DList<R<Student>> {
        if max > 0.0 {
            let mut i = 0;
            while i < list.size() {
                for s in list.iter() {
                    if s.borrow().tuition_fee < min {
                        list.remove(list.position_of(&s));
                    }
                }
                i += 1;
            }
        }
        if max > 0.0 {
            let mut i = 0;
            while i < list.size() {
                for s in list.iter() {
                    if s.borrow().tuition_fee > max {
                        list.remove(list.position_of(&s));
                    }
                }
                i += 1;
            }
        }
        list
    }

    fn pass_payment_status_filter(list: DList<R<Student>>, status: &str) -> DList<R<Student>> {
        if status == "1" {
            let mut i = 0;
            while i < list.size() {
                for s in list.iter() {
                    if !s.borrow().tuition_fee_status {
                        list.remove(list.position_of(&s));
                        break;
                    }
                }
                i += 1;
            }
        } else if status == "2" {
            let mut i = 0;
            while i < list.size() {
                for s in list.iter() {
                    if s.borrow().tuition_fee_status {
                        list.remove(list.position_of(&s));
                    }
                }
                i += 1;
            }
        }
        list
    }

    fn pass_course_filter(&self, course_filter: Option<&DList<String>>) -> DList<String> {
        let list = DList::new();
        match course_filter {
            Some(filter) => {
                for f in filter.iter() {
                    for c in self.course_list.iter() {
                        let code = c.borrow().course_code.clone();
                        if upper(&f) == upper(&code) {
                            list.add(code);
                        }
                    }
                }
            }
            None => {
                for c in self.course_list.iter() {
                    list.add(c.borrow().course_code.clone());
                }
            }
        }
        list
    }

    fn generate_filter(
        &self,
        filter_student: &DList<R<Student>>,
        filter_course: &DList<String>,
    ) -> DList<R<StudentCourseAssociation>> {
        let list = DList::new();
        for e in self.student_course_list.iter() {
            for i in 0..filter_student.size() {
                let (sid, code) = {
                    let a = e.borrow();
                    (a.student_id.clone(), a.course_code.clone())
                };
                if filter_course.contains(&code) {
                    let Some(s) = filter_student.get(i) else {
                        npe("Cannot invoke \"entity.Student.getStudentId()\" because the return value of \"adt.DoublyLinkedList.get(int)\" is null");
                    };
                    if sid == s.borrow().student_id {
                        list.add(e.clone());
                    }
                }
            }
        }
        list
    }
}

// ======================================================= Report

struct Report {
    menu: Menu,
    student_list: DList<R<Student>>,
    rejected_list: DList<R<Registrant>>,
    course_list: DList<R<Course>>,
    student_course_list: DList<R<StudentCourseAssociation>>,
}

fn pad_string(input: &str, length: i32) -> String {
    let len = i32::try_from(jlen(input)).unwrap_or(i32::MAX);
    if len >= length {
        input.to_string()
    } else {
        format!(
            "{input}{}",
            " ".repeat(usize::try_from(length - len).unwrap_or(0))
        )
    }
}

fn jlen_i(s: &str) -> i32 {
    i32::try_from(jlen(s)).unwrap_or(i32::MAX)
}

impl Report {
    fn run(&mut self) {
        loop {
            match self.menu.display_and_get_choice() {
                1 => self.student_roster_report(),
                2 => self.financial_summary_report(),
                3 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    fn student_roster_report(&self) {
        let num_admission = self.student_list.size();
        let mut num_rejection = self.rejected_list.size();
        let (mut male_a, mut female_a, mut male_r, mut female_r) = (0, 0, 0, 0);
        let (mut total_paid, mut total_unpaid, mut total_regis) = (0.0, 0.0, 0.0);
        let (mut total_cgpa, mut total_a_cgpa, mut total_r_cgpa) = (0.0, 0.0, 0.0);
        let codes: DList<String> = DList::new();
        let apps: DList<i32> = DList::new();
        let count_programme = |code: String| {
            let index = codes.position_of(&code);
            if index == -1 {
                codes.add(code);
                apps.add(1);
            } else {
                let v = apps.get(index).unwrap_or(0);
                apps.set(index, v.wrapping_add(1));
            }
        };
        for e in self.student_list.iter() {
            let e = e.borrow();
            total_cgpa += e.reg.high_school_result;
            total_a_cgpa += e.reg.high_school_result;
            if e.reg.gender == "M" {
                male_a += 1;
            } else {
                female_a += 1;
            }
            if e.reg.regis_fee_status {
                total_paid += e.reg.registration_fee;
            } else {
                total_unpaid += e.reg.registration_fee;
            }
            total_regis += e.reg.registration_fee;
            count_programme(e.reg.chosen_programme.clone());
        }
        for e in self.rejected_list.iter() {
            let e = e.borrow();
            total_cgpa += e.high_school_result;
            total_r_cgpa += e.high_school_result;
            if e.gender == "M" {
                male_r += 1;
            } else {
                female_r += 1;
            }
            count_programme(e.chosen_programme.clone());
        }
        let avg_cgpa = total_cgpa / f64::from(self.student_list.size() + self.rejected_list.size());
        let avg_a = total_a_cgpa / f64::from(self.student_list.size());
        let avg_r = total_r_cgpa / f64::from(self.rejected_list.size());

        // StudentRegistrationManagementReportUI.studentRosterReport
        ui::next_slide();
        let total = num_admission + num_rejection;
        println("[========================= Student Roster Report =========================]\n");
        let admission = format!(
            "{}{num_admission} ({}%)",
            pad_string("Number of Admission =>", 23),
            idiv(
                num_admission.wrapping_mul(100),
                num_admission + num_rejection
            )
        );
        let rejection = format!(
            "{}{num_rejection} ({}%)",
            pad_string("Number of Rejection =>", 23),
            idiv(
                num_rejection.wrapping_mul(100),
                num_admission + num_rejection
            )
        );
        println(&format!(
            "{admission}{}{rejection}",
            pad_string("", 40 - jlen_i(&admission))
        ));
        if num_rejection == 0 {
            num_rejection = 1;
        }
        let male_a_s = format!(
            "{}{male_a} ({}%)",
            pad_string("Male Admission      =>", 23),
            idiv(male_a * 100, num_admission)
        );
        let male_r_s = format!(
            "{}{male_r} ({}%)",
            pad_string("Male Rejection      =>", 23),
            idiv(male_r * 100, num_rejection)
        );
        let female_a_s = format!(
            "{}{female_a} ({}%)",
            pad_string("Female Admission    =>", 23),
            idiv(female_a * 100, num_admission)
        );
        let female_r_s = format!(
            "{}{female_r} ({}%)",
            pad_string("Female Rejection    =>", 23),
            idiv(female_r * 100, num_rejection)
        );
        println("\nGender Distribution:");
        println(&format!(
            "{male_a_s}{}{male_r_s}",
            pad_string("", 40 - jlen_i(&male_a_s))
        ));
        println(&format!(
            "{female_a_s}{}{female_r_s}",
            pad_string("", 40 - jlen_i(&female_a_s))
        ));
        println(&format!(
            "\nRegistrant Highschool CGPA: Average = {}",
            fixed(avg_cgpa, 2)
        ));
        println(&format!(
            "Avg Admission CGPA  => {}             Avg Rejection CGPA  => {}",
            fixed(avg_a, 2),
            fixed(avg_r, 2)
        ));
        println("\nProgramme Summary:");
        println("--------------------------------------");
        for i in 0..codes.size() {
            let code = codes.get(i).unwrap_or_default();
            let n = apps.get(i).unwrap_or(0);
            println(&format!(
                "  {} | {n} ({}%)",
                pad_string(&code, 10),
                idiv(n.wrapping_mul(100), total)
            ));
        }
        println("--------------------------------------");
        let paid = format!(
            "{}{}",
            pad_string("  Amount of Paid         : ", 25),
            fixed(total_paid, 2)
        );
        let unpaid = format!(
            "{}{}",
            pad_string("  Amount of Unpaid       : ", 25),
            fixed(total_unpaid, 2)
        );
        let total_fee = format!(
            "{}{}",
            pad_string("  Total Registration Fee : ", 25),
            fixed(total_regis, 2)
        );
        println("\nRegistration Fee Payment Summary:");
        println(&format!(
            "--------------------------------------\n{paid}\n{unpaid}\n--------------------------------------\n{total_fee}"
        ));
        println("\n[============================= END of Report =============================]");
    }

    fn financial_summary_report(&self) {
        let num_courses = self.course_list.size();
        let num_students = self.student_list.size();
        let mut num_registered = 0;
        for e in self.student_list.iter() {
            if e.borrow().tuition_fee != 0.0 {
                num_registered += 1;
            }
        }
        let num_unregistered = num_students - num_registered;
        let codes: DList<String> = DList::new();
        let regs: DList<i32> = DList::new();
        let prices: DList<f64> = DList::new();
        for e in self.student_course_list.iter() {
            let (code, price) = {
                let a = e.borrow();
                (a.course_code.clone(), a.price)
            };
            let index = codes.position_of(&code);
            if index == -1 {
                codes.add(code);
                regs.add(1);
                prices.add(price);
            } else {
                let v = regs.get(index).unwrap_or(0);
                regs.set(index, v.wrapping_add(1));
            }
        }
        let mut paid_amount = 0.0;
        for e in self.student_list.iter() {
            let e = e.borrow();
            if e.tuition_fee_status {
                paid_amount += e.tuition_fee;
            }
        }

        // StudentRegistrationManagementReportUI.generateRegistrationReport
        ui::next_slide();
        let mut total_tuition = 0.0;
        for i in 0..codes.size() {
            total_tuition += f64::from(regs.get(i).unwrap_or(0)) * prices.get(i).unwrap_or(0.0);
        }
        let average = total_tuition / f64::from(num_registered);
        let dash = "-------------------------------------------------------------------------";
        println("[===================== Courses Registration Report =====================]\n");
        println(&format!("Number of Courses               => {num_courses}"));
        println(&format!(
            "Number of Student               => {num_students}"
        ));
        println(&format!(
            "Number of Student Registered    => {num_registered} ({}%)",
            idiv(num_registered.wrapping_mul(100), num_students)
        ));
        println(&format!(
            "Number of Student No Registered => {num_unregistered} ({}%)",
            idiv(num_unregistered.wrapping_mul(100), num_students)
        ));
        println("");
        println("Course Apply Summary:");
        println(dash);
        print(&format!(
            "{} | {} | {} | {}\n",
            left("Course Code", 12),
            left("Number of Register", 18),
            left("Course Price", 12),
            left("Subtotal", 8)
        ));
        println(dash);
        let mut total = 0.0;
        for i in 0..codes.size() {
            let n = regs.get(i).unwrap_or(0);
            let price = prices.get(i).unwrap_or(0.0);
            let subtotal = f64::from(n) * price;
            print(&format!(
                "{} | {} | {} | {}\n",
                left(&codes.get(i).unwrap_or_default(), 12),
                left(&n.to_string(), 18),
                left(&fixed(price, 2), 12),
                left(&fixed(subtotal, 2), 8)
            ));
            total += subtotal;
        }
        println(dash);
        print(&format!("{} {}\n", right("Total:", 50), fixed(total, 2)));
        println(dash);
        println("");
        println("Tuition Fee Summary:");
        print(&format!(
            "Average Tuition Fee per Student => ${}\n",
            fixed(average, 2)
        ));
        println("----------------------------------------------");
        println(&format!(
            "  Amount of Paid         : ${}",
            fixed(paid_amount, 2)
        ));
        println(&format!(
            "  Amount of Unpaid       : ${}",
            fixed(total_tuition - paid_amount, 2)
        ));
        println("----------------------------------------------");
        println(&format!(
            "  Total Registration Fee : ${}",
            fixed(total_tuition, 2)
        ));
        println("");
        println("[============================= END of Report =============================]");
    }
}

// ======================================================= Subsystem

pub struct StudentRegistrationManagementSubsystem {
    menu: Menu,
    student_management: StudentManagement,
    student_courses_management: StudentCoursesManagement,
    report: Report,
}

pub struct SrmsData {
    pub registrant_queue: Queue<R<Registrant>>,
    pub student_list: DList<R<Student>>,
    pub course_list: DList<R<Course>>,
    pub rejected_list: DList<R<Registrant>>,
    pub black_list: DList<R<Student>>,
    pub removed_list: DList<R<Student>>,
    pub student_course_list: DList<R<StudentCourseAssociation>>,
    pub student_course_history: DList<R<StudentCourseAssociation>>,
    pub programme_course_list: DList<R<ProgrammeCourseAssociation>>,
    pub programme_list: DList<R<Programme>>,
}

impl StudentRegistrationManagementSubsystem {
    pub fn new(d: SrmsData) -> Self {
        Self {
            menu: Menu::of(
                "Student Registration Management",
                &[
                    "Student Management",
                    "Student Courses Management",
                    "Report",
                    "Exit",
                ],
            ),
            student_management: StudentManagement {
                ui: StudentManagementUi::new(),
                registrant_queue: d.registrant_queue,
                student_list: d.student_list.clone(),
                rejected_list: d.rejected_list.clone(),
                black_list: d.black_list,
                removed_list: d.removed_list,
                programme_list: d.programme_list,
                regis_status: true,
            },
            student_courses_management: StudentCoursesManagement {
                ui: StudentCoursesManagementUi {
                    menu: Menu::of(
                        "Student Registration Management | Student Courses Management",
                        &[
                            "Course(s) Application",
                            "Remove Student Course(s)",
                            "Search Student Registered Course(s)",
                            "List Student for Course(s)",
                            "Course Registration History",
                            "Exit",
                        ],
                    ),
                    scanner: Scanner::new(),
                },
                student_list: d.student_list.clone(),
                course_list: d.course_list.clone(),
                student_course_list: d.student_course_list.clone(),
                student_course_history: d.student_course_history,
                programme_course_list: d.programme_course_list,
            },
            report: Report {
                menu: Menu::of(
                    "Student Registration Management | Student Registration Management Report",
                    &[
                        "Student Roster Report",
                        "Courses Registration Report",
                        "Exit",
                    ],
                ),
                student_list: d.student_list,
                rejected_list: d.rejected_list,
                course_list: d.course_list,
                student_course_list: d.student_course_list,
            },
        }
    }

    pub fn run(&mut self) {
        loop {
            match self.menu.display_and_get_choice() {
                1 => self.student_management.run(),
                2 => self.student_courses_management.run(),
                3 => self.report.run(),
                4 => break,
                _ => {}
            }
        }
        ui::exit();
    }
}
