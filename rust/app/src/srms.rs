//! Student Registration Management Subsystem: the original
//! `StudentRegistrationManagementSubsystem`, `StudentManagement`,
//! `StudentCoursesManagement`, `StudentRegistrationManagementReport` and
//! their boundary classes.

use crate::choices;
use crate::entity::{
    Course, Faculty, Filter, Programme, Registrant, Student, StudentCourseAssociation,
    TutorialGroup, R,
};
use crate::java::num::{fixed, parse_double, parse_int};
use crate::java::text::{eq_ignore_case, is_email, jlen, left, lower, right, split, trim, upper};
use crate::java::{npe, print, println, DList, JObj, LocalDate, Queue};
use crate::tgms::is_rep;
use crate::ui::{self, Choice, Kind, Menu, Question};
use crate::university::University;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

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

const TAKEN: &str = "Someone with this name and email is already registered.";

/// The name and email of someone who is in the university.
type Known = (String, String);

fn is_taken(name: &str, email: &str, others: &[Known]) -> bool {
    others.iter().any(|other| is_same(other, name, email))
}

fn is_same(person: &Known, name: &str, email: &str) -> bool {
    eq_ignore_case(&person.0, name) && eq_ignore_case(&person.1, email)
}

/// `percent(part, whole)`: `part * 100 / whole` in `int`, or 0 for an
/// empty whole.
fn percent(part: i32, whole: i32) -> i32 {
    if whole == 0 {
        0
    } else {
        part.wrapping_mul(100).wrapping_div(whole)
    }
}

/// `average(total, count)`: 0 for an empty count.
fn average(total: f64, count: i32) -> f64 {
    if count == 0 {
        0.0
    } else {
        total / f64::from(count)
    }
}

/// `getStudent(studentList)`: the last student with the ID wins.
fn get_student(student_list: &DList<R<Student>>) -> Option<R<Student>> {
    find_student(student_list, choices::students(student_list))
}

/// The same, where only the students in `offered` are of use.
fn find_student(student_list: &DList<R<Student>>, offered: Vec<Choice>) -> Option<R<Student>> {
    let mut s = None;
    let question = Question::new("Enter student ID", ": ", Kind::Id).with(offered);
    let student_id = upper(&trim(&question.ask()));
    if !student_list.is_empty() {
        for e in student_list.iter() {
            if e.borrow().student_id == student_id {
                s = Some(e);
            }
        }
    }
    s
}

// ======================================================= StudentManagementUI

struct StudentManagementUi {
    menu: Menu,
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
        let line = ui::ask("Press 'R' to retry or ELSE to quit", ": ", Kind::Retry);
        let decision = upper(&trim(&line));
        decision == "R"
    }

    /// `askName`: `None` when the user gives up.
    fn ask_name(&mut self, question: &Question, email: &str, others: &[Known]) -> Option<String> {
        loop {
            let name = upper(&trim(&question.ask()));
            if !valid_name(&name) {
                ui::message("Invalid name format.");
            } else if is_taken(&name, email, others) {
                ui::message(TAKEN);
            } else {
                return Some(name);
            }
            if !self.retry() {
                return None;
            }
        }
    }

    /// `askEmail`: `None` when the user gives up.
    fn ask_email(&mut self, question: &Question, name: &str, others: &[Known]) -> Option<String> {
        loop {
            let email = trim(&question.ask());
            if !is_email(&email) {
                ui::message("Invalid email format.");
            } else if is_taken(name, &email, others) {
                ui::message(TAKEN);
            } else {
                return Some(email);
            }
            if !self.retry() {
                return None;
            }
        }
    }

    /// `None` when the user gives up. No one in `others` may have the same
    /// name and email.
    fn input_registrant_details(
        &mut self,
        programme_list: &DList<R<Programme>>,
        others: &[Known],
    ) -> Option<Registrant> {
        ui::heading("Registrant Details");
        let question = Question::new("Registrant Name", "  : ", Kind::Text);
        let name = self.ask_name(&question, "", others)?;
        let question = Question::new("Registrant Email", " : ", Kind::Text);
        let email = self.ask_email(&question, &name, others)?;
        println("\nProgramme List   :");
        for e in programme_list.iter() {
            let e = e.borrow();
            println(&format!("- {}: {}", e.programme_id, e.programme_name));
        }
        let chosen_program = loop {
            let question = Question::new("Chosen Program ID", ": ", Kind::Id)
                .with(choices::programmes(programme_list));
            let chosen = upper(&trim(&question.ask()));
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
            println("");
            let question = Question::new("Gender", " (M/F)     : ", Kind::Value)
                .or("M", "Male")
                .or("F", "Female");
            let gender = upper(&trim(&question.ask()));
            if gender == "M" || gender == "F" {
                break gender;
            }
            ui::message("Invalid gender.");
            if !self.retry() {
                return None;
            }
        };
        let high_school_result = loop {
            match parse_double(&ui::ask("High School CGPA", " : ", Kind::Number)) {
                Ok(v) => {
                    if (0.0..=4.0).contains(&v) {
                        break v.abs(); // -0.0 becomes 0.0
                    }
                    ui::note("Invalid CGPA.");
                }
                Err(_) => ui::note("Invalid input. Please enter a valid number."),
            }
            if !self.retry() {
                return None;
            }
        };
        let registration_date = LocalDate::now();
        let regis_fee_status = ui::yes_or_no("Registration Fee Paid", false);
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

    /// `None` when the registrant is rejected, as one of these students always
    /// is.
    fn approve_registrant(
        &mut self,
        registrant: &R<Registrant>,
        students: &DList<R<Student>>,
    ) -> Option<R<Student>> {
        ui::next_slide();
        println(&registrant.borrow().details());
        for student in students.iter() {
            let student = student.borrow();
            let registrant = registrant.borrow();
            let known = (student.reg.name.clone(), student.reg.email.clone());
            if is_same(&known, &registrant.name, &registrant.email) {
                ui::message(&format!(
                    "Already registered as {}. Registrant Rejected.",
                    student.student_id
                ));
                return None;
            }
        }
        // Any answer takes the registrant out of the queue, so none of them is a way back.
        let approved = ui::either("Approve registrant?", "Approve", "Reject");
        ui::next_slide();
        if approved {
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
        ui::yes_or_no("Continue?", false)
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
        let mut sorted: DList<R<Student>> = DList::new();
        for e in student_list.iter() {
            sorted.add(e);
        }
        loop {
            sorted.sort();
            println("*Sorted by registered date*");
            let select = ui::choose(
                &[
                    "All",
                    "Recent Ten(10)",
                    "Oldest Ten(10)",
                    "Fail Registration Fee Payment",
                    "Fail Tuition Fee Payment",
                ],
                "Exit",
            );
            match select.as_str() {
                "1" => {
                    ui::next_slide();
                    sorted.sort();
                    Self::print_table("All Students:", &sorted.to_jstring());
                }
                "2" => {
                    ui::next_slide();
                    // Stays reversed, which decides the order within a day.
                    let reversed = DList::new();
                    for e in sorted.iter() {
                        reversed.add_at(e, 0);
                    }
                    sorted = reversed;
                    let top: DList<R<Student>> = DList::new();
                    for e in sorted.iter() {
                        if top.size() < 10 {
                            top.add(e);
                        }
                    }
                    Self::print_table("Recent Ten Students:", &top.to_jstring());
                }
                "3" => {
                    ui::next_slide();
                    sorted.sort();
                    let bottom: DList<R<Student>> = DList::new();
                    for e in sorted.iter() {
                        if bottom.size() < 10 {
                            bottom.add(e);
                        }
                    }
                    Self::print_table("Oldest Ten Students:", &bottom.to_jstring());
                }
                "4" => {
                    ui::next_slide();
                    sorted.sort();
                    let unpaid: DList<R<Student>> = DList::new();
                    for e in sorted.iter() {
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
                    for e in sorted.iter() {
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
        Self::show_regis_status(regis_status);
        if ui::yes_or_no("Switch registration status?", false) {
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

    fn confirm_change(&mut self, original: &str, new: &str) -> bool {
        ui::next_slide();
        println(&format!("Original: {original}"));
        println(&format!("New     : {new}"));
        ui::yes_or_no("Confirm modification?", false)
    }

    fn switch_status(&mut self, label: &str, paid: bool) -> bool {
        ui::next_slide();
        let paid = if paid { "Paid" } else { "Unpaid" };
        println(&format!("{label}: {paid}"));
        ui::yes_or_no("Switch this payment status?", false)
    }

    /// Whether the student was changed. No one in `others` may have the same
    /// name and email.
    fn amend_student_details(&mut self, s: &R<Student>, others: &[Known]) -> bool {
        let mut edited = false;
        let mut exit = false;
        while !exit {
            ui::next_slide();
            println(&s.borrow().details());
            println("*Select edit section*");
            let select1 = ui::choose(&["Personal Information", "Fee Payment Status"], "Exit");
            ui::next_slide();
            match select1.as_str() {
                "1" => {
                    let select2 = ui::choose(&["Name", "Email"], "Back");
                    match select2.as_str() {
                        "1" => {
                            ui::next_slide();
                            let original = s.borrow().reg.name.clone();
                            println(&format!("Original Name: {original}"));
                            let question =
                                Question::new("Enter new name for student", ": ", Kind::Text)
                                    .current(&original);
                            let email = s.borrow().reg.email.clone();
                            let Some(new_name) = self.ask_name(&question, &email, others) else {
                                return false;
                            };
                            if self.confirm_change(&original, &new_name) {
                                s.borrow_mut().reg.name = new_name;
                                edited = true;
                            }
                            exit = true;
                        }
                        "2" => {
                            ui::next_slide();
                            let original = s.borrow().reg.email.clone();
                            println(&format!("Original Email: {original}"));
                            let question =
                                Question::new("Enter new email for student", ": ", Kind::Text)
                                    .current(&original);
                            let name = s.borrow().reg.name.clone();
                            let Some(new_email) = self.ask_email(&question, &name, others) else {
                                return false;
                            };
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
                    let select2 = ui::choose(
                        &[
                            "Registration Fee Payment Status",
                            "Tuition Fee Payment Status",
                        ],
                        "Back",
                    );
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
                            if paid && s.borrow().tuition_fee == 0.0 {
                                ui::message("This student has no tuition fee to pay.");
                                return false;
                            }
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
        println("=========================================================================");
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
            if !paid && due.is_some_and(|d| d.is_before(LocalDate::now())) {
                list2.add(e);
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
            black_list_student = get_student(&combined);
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
    tutorial_group_list: DList<R<TutorialGroup>>,
    waiting_list_history: DList<R<Student>>,
    student_course_list: DList<R<StudentCourseAssociation>>,
    student_course_history: DList<R<StudentCourseAssociation>>,
    regis_status: R<bool>,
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
                5 => {
                    let is_open = *self.regis_status.borrow();
                    let is_open = self.ui.set_to_reject(is_open);
                    *self.regis_status.borrow_mut() = is_open;
                }
                6 => break,
                _ => {}
            }
        }
        ui::exit();
    }

    /// `everyoneBut`: the registrants in the queue and the students on the
    /// roll and on the blacklist, without one of them.
    fn everyone_but(&self, one: Option<&R<Student>>) -> Vec<Known> {
        let mut others = Vec::new();
        for registrant in self.registrant_queue.iter() {
            let registrant = registrant.borrow();
            others.push((registrant.name.clone(), registrant.email.clone()));
        }
        for list in [&self.student_list, &self.black_list] {
            for student in list.iter() {
                if !one.is_some_and(|one| Rc::ptr_eq(one, &student)) {
                    let student = student.borrow();
                    others.push((student.reg.name.clone(), student.reg.email.clone()));
                }
            }
        }
        others
    }

    fn add_new_registrant(&mut self) {
        ui::next_slide();
        let is_open = *self.regis_status.borrow();
        if is_open {
            let others = self.everyone_but(None);
            match self
                .ui
                .input_registrant_details(&self.programme_list, &others)
            {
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
            StudentManagementUi::show_regis_status(is_open);
        }
    }

    fn add_new_student(&mut self, manual: bool) {
        if manual {
            ui::next_slide();
            let others = self.everyone_but(None);
            match self
                .ui
                .input_registrant_details(&self.programme_list, &others)
            {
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
                    Some(coming) => match self.ui.approve_registrant(
                        &coming,
                        &DList::combine(&self.student_list, &self.black_list),
                    ) {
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
        match get_student(&self.student_list) {
            Some(s) => {
                let others = self.everyone_but(Some(&s));
                if self.ui.amend_student_details(&s, &others) {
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
                3 => self.remove_from_black_list(),
                4 => self.remove_student(),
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
                if ui::confirm_removal_ui(&format!(
                    "{details}This student will be moved to the blacklist.\n{}Courses and fees stay.\n",
                    self.describe_places(&s)
                )) {
                    self.leave_places(&s);
                    self.black_list.add(s.clone());
                    self.student_list.remove(self.student_list.position_of(&s));
                } else {
                    ui::message("Add student to blacklist cancelled.");
                }
            }
            None => ui::message("Student ID not found."),
        }
    }

    fn remove_from_black_list(&mut self) {
        if self.black_list.is_empty() {
            ui::message("No student in blacklist.");
            return;
        }
        match get_student(&self.black_list) {
            Some(s) => {
                ui::next_slide();
                let details = s.borrow().details();
                if ui::confirm_removal_ui(&details) {
                    self.student_list.add(s.clone());
                    self.black_list.remove(self.black_list.position_of(&s));
                } else {
                    ui::message("Student move cancelled.");
                }
            }
            None => ui::message("Student ID not found."),
        }
    }

    fn remove_student(&mut self) {
        if self.black_list.is_empty() {
            ui::message("No student in blacklist.");
            return;
        }
        match get_student(&self.black_list) {
            Some(s) => {
                ui::next_slide();
                let details = s.borrow().details();
                if ui::confirm_removal_ui(&format!(
                    "{details}This student will be removed for good.\n{}{}",
                    self.describe_places(&s),
                    self.describe_courses(&s)
                )) {
                    self.leave_places(&s);
                    self.drop_courses(&s);
                    self.removed_list.add(s.clone());
                    self.black_list.remove(self.black_list.position_of(&s));
                } else {
                    ui::message("Student remove cancelled.");
                }
            }
            None => ui::message("Student ID not found."),
        }
    }

    /// The places that the student will lose, a line for each.
    fn describe_places(&self, student: &R<Student>) -> String {
        let mut places = String::new();
        for group in self.tutorial_group_list.iter() {
            if group.borrow().enrolled_students.contains(student) {
                let end = if is_rep(&group, student) {
                    ", also as representative."
                } else {
                    "."
                };
                places.push_str(&format!(
                    "The place in tutorial group {} will be lost{end}\n",
                    group.borrow().group_id
                ));
            }
        }
        for programme in self.programme_list.iter() {
            let programme = programme.borrow();
            if programme.waiting_list_queue.iter().any(|e| e.jeq(student)) {
                places.push_str(&format!(
                    "The place in the waiting list of {} will be lost.\n",
                    programme.programme_id
                ));
            }
        }
        places
    }

    /// Takes the student out of the tutorial group and the waiting list.
    fn leave_places(&self, student: &R<Student>) {
        for group in self.tutorial_group_list.iter() {
            let students = group.borrow().enrolled_students.clone();
            students.remove(students.position_of(student));
            if is_rep(&group, student) {
                group.borrow_mut().group_rep = None;
            }
        }
        for programme in self.programme_list.iter() {
            let queue = programme.borrow().waiting_list_queue.clone();
            // Once around, without the student.
            for _ in 0..queue.size() {
                if let Some(first) = queue.dequeue() {
                    if !first.jeq(student) {
                        queue.enqueue(first);
                    }
                }
            }
        }
        // Back on the roll, the student can be queued again.
        self.waiting_list_history
            .remove(self.waiting_list_history.position_of(student));
    }

    fn describe_courses(&self, student: &R<Student>) -> String {
        let student = student.borrow();
        let mut courses: i32 = 0;
        for e in self.student_course_list.iter() {
            if e.borrow().student_id == student.student_id {
                courses = courses.wrapping_add(1);
            }
        }
        let mut text = String::new();
        if courses != 0 {
            text.push_str(&format!("{courses} course(s) will be dropped.\n"));
        }
        if !student.tuition_fee_status && student.tuition_fee != 0.0 {
            text.push_str(&format!(
                "The tuition fee of ${} is still owed.\n",
                fixed(student.tuition_fee, 2)
            ));
        }
        text
    }

    /// Moves the courses to the history. The fee stays, as a debt.
    fn drop_courses(&self, student: &R<Student>) {
        let student_id = student.borrow().student_id.clone();
        for e in self.student_course_list.iter() {
            if e.borrow().student_id == student_id {
                e.borrow_mut().removed_date = Some(LocalDate::now());
                self.student_course_history.add(e.clone());
                self.student_course_list
                    .remove(self.student_course_list.position_of(&e));
            }
        }
    }
}

// ======================================================= StudentCoursesManagementUI

/// A fee of 0 or more, or 0 for `-`.
fn parse_fee(input: &str) -> Option<f64> {
    if input == "-" {
        return Some(0.0);
    }
    parse_double(input)
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

struct StudentCoursesManagementUi {
    menu: Menu,
}

impl StudentCoursesManagementUi {
    fn show_applicable_courses(
        student: &R<Student>,
        main_courses: &DList<R<Course>>,
        elective_courses: &DList<R<Course>>,
        fee: f64,
    ) {
        ui::heading("Applicable Courses");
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
                println(&format!("- {}", c.borrow().course_code));
            }
        }
        println(&format!("Tuition Fee : ${}", fixed(fee, 2)));
        println("\nElective Courses:");
        if elective_courses.is_empty() {
            println("No elective courses available.");
        } else {
            for c in elective_courses.iter() {
                println(&format!("- {}", c.borrow().course_code));
            }
        }
    }

    fn get_number_of_e_courses(&mut self, elective_courses: &DList<R<Course>>) -> i32 {
        let mut question = Question::new(
            "Enter the number of elective courses you want to select",
            ": ",
            Kind::Number,
        );
        let n = loop {
            if let Ok(n) = parse_int(&trim(&question.ask())) {
                break n;
            }
            ui::message("Please enter a valid number.");
            // The console shows the question once.
            question.console = String::new();
        };
        if n <= 0 || n > elective_courses.size() {
            ui::note(&format!(
                "Please enter a number between 1 and {}.",
                elective_courses.size()
            ));
        }
        n
    }

    /// Adds one of `electives` to `picked`.
    fn select_e_courses(&mut self, electives: &DList<R<Course>>, picked: &DList<R<Course>>) {
        let left = DList::new();
        for c in electives.iter() {
            if !picked.contains(&c) {
                left.add(c);
            }
        }
        let question =
            Question::new("Enter course code", ": ", Kind::Id).with(choices::courses(&left));
        loop {
            let code = upper(&trim(&question.ask()));
            let course = electives.iter().find(|c| c.borrow().course_code == code);
            match course {
                Some(course) if !picked.contains(&course) => {
                    picked.add(course);
                    return;
                }
                Some(_) => {
                    ui::note("You have already selected this course. Please select another one.");
                }
                None => ui::note(
                    "Invalid course code. Please select from the available elective courses.",
                ),
            }
        }
    }

    fn show_selected_courses(
        student: &R<Student>,
        selected: &DList<R<StudentCourseAssociation>>,
        fee: f64,
    ) -> bool {
        let mut formatted = String::new();
        for c in selected.iter() {
            let c = c.borrow();
            formatted.push_str(&format!("- {} {}\n", c.course_code, c.course_type));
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
        ui::heading("Enrolled Courses");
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
        course_list: &DList<R<Course>>,
    ) -> Option<String> {
        let codes = DList::new();
        for e in enrolled.iter() {
            codes.add(e.borrow().course_code.clone());
        }
        let question = Question::new(
            "Enter the course code to remove",
            " (0 to remove all): ",
            Kind::Id,
        )
        .with(choices::courses_with(&codes, course_list))
        .or("0", "Remove all of them");
        let option = upper(&trim(&question.ask()));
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
        ui::yes_or_no("Confirm removal?", true)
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

    fn get_filter(
        &mut self,
        programme_list: &DList<R<Programme>>,
        course_list: &DList<R<Course>>,
        student_course_list: &DList<R<StudentCourseAssociation>>,
    ) -> Filter {
        let programme_filter = DList::new();
        let course_filter = DList::new();
        println("Set Filters or Criteria: ");
        let question = Question::new("Enter programme code", " (or 0 to finish): ", Kind::Id)
            .or("0", "Finish")
            .with(choices::programmes(programme_list));
        loop {
            let code = upper(&trim(&question.ask()));
            if code == "0" {
                break;
            }
            programme_filter.add(code);
        }
        let min_fee = loop {
            let question = Question::new(
                "Enter minimum fee",
                " (or 0/- for no minimum): ",
                Kind::Number,
            )
            .or("0", "No minimum");
            if let Some(fee) = parse_fee(&trim(&question.ask())) {
                break fee;
            }
            ui::message("Invalid input, please enter a valid number for minimum fee.");
        };
        let max_fee = loop {
            let question = Question::new(
                "Enter maximum fee",
                " (or 0/- for no maximum): ",
                Kind::Number,
            )
            .or("0", "No maximum");
            if let Some(fee) = parse_fee(&trim(&question.ask())) {
                break fee;
            }
            ui::message("Invalid input, please enter a valid number for maximum fee.");
        };
        let question = Question::new(
            "Enter payment status",
            " ([1]paid, [2]unpaid, [Else]no filter): ",
            Kind::Value,
        )
        .or("1", "Paid")
        .or("2", "Unpaid")
        .or("", "Either");
        let payment = trim(&lower(&question.ask()));
        let codes = DList::new();
        for c in course_list.iter() {
            codes.add(c.borrow().course_code.clone());
        }
        // A removed course can still have students enrolled in it.
        for e in student_course_list.iter() {
            codes.add(e.borrow().course_code.clone());
        }
        let question = Question::new(
            "Enter course codes (separated by commas) to filter",
            ": ",
            Kind::Ids,
        )
        .with(choices::courses_with(&codes, course_list));
        let courses = split(&upper(&trim(&question.ask())), ",");
        for c in courses {
            course_filter.add(trim(&c));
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

/// A fee that is still to pay. Nothing to pay, as with free courses only,
/// counts as paid.
fn set_fee(student: &R<Student>, fee: f64, due_date: Option<LocalDate>) {
    let mut s = student.borrow_mut();
    s.tuition_fee = fee;
    s.tuition_fee_status = fee == 0.0;
    s.tuition_fee_due_date = if fee == 0.0 { None } else { due_date };
}

struct StudentCoursesManagement {
    ui: StudentCoursesManagementUi,
    student_list: DList<R<Student>>,
    programme_list: DList<R<Programme>>,
    course_list: DList<R<Course>>,
    student_course_list: DList<R<StudentCourseAssociation>>,
    student_course_history: DList<R<StudentCourseAssociation>>,
    faculty_list: DList<R<Faculty>>,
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
        let mut enrolled = HashSet::new();
        for e in self.student_course_list.iter() {
            enrolled.insert(e.borrow().student_id.clone());
        }
        let without_courses = DList::new();
        for s in self.student_list.iter() {
            if !enrolled.contains(&s.borrow().student_id) {
                without_courses.add(s);
            }
        }
        let selected = find_student(&self.student_list, choices::students(&without_courses));
        ui::next_slide();
        let Some(student) = selected else {
            ui::message("Student not found.");
            return;
        };
        if enrolled.contains(&student.borrow().student_id) {
            ui::message("Student already registered for courses, any addition are not allowed.");
            return;
        }
        match self.select_course(&student) {
            Some(enrolments) => {
                for e in enrolments.iter() {
                    self.student_course_list.add(e);
                }
            }
            None => ui::message("Student course registration cancelled."),
        }
    }

    /// The courses of a programme, from the programme's own faculty: both
    /// faculties can use the same code. Each code is there once.
    fn programme_courses(&self, programme_id: &str) -> DList<R<Course>> {
        let courses: DList<R<Course>> = DList::new();
        let codes = DList::new();
        for faculty in self.faculty_list.iter() {
            let f = faculty.borrow();
            for association in f.programme_course_list.iter() {
                let a = association.borrow();
                if a.programme_id != programme_id {
                    continue;
                }
                for course in f.course_list.iter() {
                    let code = course.borrow().course_code.clone();
                    if code == a.course_code && !codes.contains(&code) {
                        courses.add(course);
                        codes.add(code);
                    }
                }
            }
        }
        courses
    }

    /// The enrolments to make. The fee is the sum of their prices.
    fn select_course(
        &mut self,
        student: &R<Student>,
    ) -> Option<DList<R<StudentCourseAssociation>>> {
        let mut fee = 0.0;
        let main_courses = DList::new();
        let elective_courses = DList::new();
        let programme = student.borrow().reg.chosen_programme.clone();
        for course in self.programme_courses(&programme).iter() {
            let (kind, price) = {
                let c = course.borrow();
                (lower(&trim(&c.course_type)), c.price)
            };
            if kind == "main" {
                main_courses.add(course);
                fee += price;
            } else if kind == "elective" {
                elective_courses.add(course);
            }
        }
        StudentCoursesManagementUi::show_applicable_courses(
            student,
            &main_courses,
            &elective_courses,
            fee,
        );
        let picked = DList::new();
        if elective_courses.size() > 0 {
            let num = loop {
                let n = self.ui.get_number_of_e_courses(&elective_courses);
                if !(n <= 0 || n > elective_courses.size()) {
                    break n;
                }
            };
            for _ in 0..num {
                self.ui.select_e_courses(&elective_courses, &picked);
            }
            for course in elective_courses.iter() {
                if picked.contains(&course) {
                    fee += course.borrow().price;
                }
            }
        }
        ui::next_slide();
        if main_courses.is_empty() && picked.is_empty() {
            return None;
        }
        let id = student.borrow().student_id.clone();
        let enrolments = DList::new();
        for (courses, kind) in [(&main_courses, "main"), (&picked, "elective")] {
            for course in courses.iter() {
                let c = course.borrow();
                enrolments.add(StudentCourseAssociation::new(
                    &id,
                    &c.course_code,
                    kind,
                    c.price,
                ));
            }
        }
        if StudentCoursesManagementUi::show_selected_courses(student, &enrolments, fee) {
            set_fee(student, fee, Some(LocalDate::now().plus_weeks(2)));
            return Some(enrolments);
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
        let student = get_student(&self.student_list);
        ui::next_slide();
        let Some(student) = student else {
            ui::message("Student not found.");
            return;
        };
        let has_paid = {
            let s = student.borrow();
            s.tuition_fee_status && s.tuition_fee > 0.0
        };
        if has_paid {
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
        let option = self
            .ui
            .select_courses_to_remove(&enrolled, &self.course_list);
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
        let id = student.borrow().student_id.clone();
        for e in self.enrolled_courses(&id).iter() {
            let code = e.borrow().course_code.clone();
            if to_remove.contains(&code) {
                e.borrow_mut().removed_date = Some(LocalDate::now());
                self.student_course_history.add(e);
            }
        }
        for e in self.student_course_list.iter() {
            if e.borrow().removed_date.is_some() {
                self.student_course_list
                    .remove(self.student_course_list.position_of(&e));
            }
        }
        // Summed again: subtracting prices would leave rounding errors.
        let mut fee = 0.0;
        for e in self.enrolled_courses(&id).iter() {
            fee += e.borrow().price;
        }
        // Dropping a course gives no extra time to pay.
        let due_date = student.borrow().tuition_fee_due_date;
        set_fee(student, fee, due_date);
    }

    fn search_student_course(&mut self) {
        let student = get_student(&self.student_list);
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
        let filter = self.ui.get_filter(
            &self.programme_list,
            &self.course_list,
            &self.student_course_list,
        );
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
                    if s.borrow().reg.chosen_programme == p && !list.contains(&s) {
                        list.add(s);
                    }
                }
            }
        }
        list
    }

    fn pass_tuition_fee_filter(list: DList<R<Student>>, min: f64, max: f64) -> DList<R<Student>> {
        let result = DList::new();
        for s in list.iter() {
            let fee = s.borrow().tuition_fee;
            if (min > 0.0 && fee < min) || (max > 0.0 && fee > max) {
                continue;
            }
            result.add(s);
        }
        result
    }

    fn pass_payment_status_filter(list: DList<R<Student>>, status: &str) -> DList<R<Student>> {
        let result = DList::new();
        for s in list.iter() {
            let paid = s.borrow().tuition_fee_status;
            if (status == "1" && !paid) || (status == "2" && paid) {
                continue;
            }
            result.add(s);
        }
        result
    }

    fn pass_course_filter(&self, course_filter: Option<&DList<String>>) -> DList<String> {
        let list = DList::new();
        match course_filter {
            Some(filter) => {
                for f in filter.iter() {
                    for c in self.course_list.iter() {
                        let code = c.borrow().course_code.clone();
                        if upper(&f) == upper(&code) && !list.contains(&code) {
                            list.add(code);
                        }
                    }
                    // A removed course can still have students enrolled in it.
                    for e in self.student_course_list.iter() {
                        let code = e.borrow().course_code.clone();
                        if eq_ignore_case(&f, &code) && !list.contains(&code) {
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
        let num_rejection = self.rejected_list.size();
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
        let avg_cgpa = average(
            total_cgpa,
            self.student_list.size() + self.rejected_list.size(),
        );
        let avg_a = average(total_a_cgpa, self.student_list.size());
        let avg_r = average(total_r_cgpa, self.rejected_list.size());

        // StudentRegistrationManagementReportUI.studentRosterReport
        ui::next_slide();
        let total = num_admission + num_rejection;
        println("[========================= Student Roster Report =========================]\n");
        let admission = format!(
            "{}{num_admission} ({}%)",
            pad_string("Number of Admission =>", 23),
            percent(num_admission, num_admission + num_rejection)
        );
        let rejection = format!(
            "{}{num_rejection} ({}%)",
            pad_string("Number of Rejection =>", 23),
            percent(num_rejection, num_admission + num_rejection)
        );
        println(&format!(
            "{admission}{}{rejection}",
            pad_string("", 40 - jlen_i(&admission))
        ));
        let male_a_s = format!(
            "{}{male_a} ({}%)",
            pad_string("Male Admission      =>", 23),
            percent(male_a, num_admission)
        );
        let male_r_s = format!(
            "{}{male_r} ({}%)",
            pad_string("Male Rejection      =>", 23),
            percent(male_r, num_rejection)
        );
        let female_a_s = format!(
            "{}{female_a} ({}%)",
            pad_string("Female Admission    =>", 23),
            percent(female_a, num_admission)
        );
        let female_r_s = format!(
            "{}{female_r} ({}%)",
            pad_string("Female Rejection    =>", 23),
            percent(female_r, num_rejection)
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
                percent(n, total)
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
        let mut on_roll = HashMap::new();
        for s in self.student_list.iter() {
            let s = s.borrow();
            on_roll.insert(s.student_id.clone(), s.tuition_fee_status);
        }
        let mut registered = HashSet::new();
        let mut num_registered = 0;
        let codes: DList<String> = DList::new();
        let regs: DList<i32> = DList::new();
        let subtotals: DList<f64> = DList::new();
        let (mut paid_amount, mut unpaid_amount) = (0.0, 0.0);
        for e in self.student_course_list.iter() {
            let e = e.borrow();
            let Some(paid) = on_roll.get(&e.student_id) else {
                continue;
            };
            if registered.insert(e.student_id.clone()) {
                num_registered += 1;
            }
            // The price of a course can change, so each enrolment has its own.
            if *paid {
                paid_amount += e.price;
            } else {
                unpaid_amount += e.price;
            }
            let index = codes.position_of(&e.course_code);
            if index == -1 {
                codes.add(e.course_code.clone());
                regs.add(1);
                subtotals.add(e.price);
            } else {
                regs.set(index, regs.get(index).unwrap_or(0).wrapping_add(1));
                subtotals.set(index, subtotals.get(index).unwrap_or(0.0) + e.price);
            }
        }

        // StudentRegistrationManagementReportUI.generateRegistrationReport
        ui::next_slide();
        let num_unregistered = num_students - num_registered;
        let total_tuition = paid_amount + unpaid_amount;
        let average = average(total_tuition, num_registered);
        let dash = "-------------------------------------------------------------------------";
        println("[===================== Courses Registration Report =====================]\n");
        println(&format!("Number of Courses               => {num_courses}"));
        println(&format!(
            "Number of Student               => {num_students}"
        ));
        println(&format!(
            "Number of Student Registered    => {num_registered} ({}%)",
            percent(num_registered, num_students)
        ));
        println(&format!(
            "Number of Student No Registered => {num_unregistered} ({}%)",
            percent(num_unregistered, num_students)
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
        for i in 0..codes.size() {
            let code = codes.get(i).unwrap_or_default();
            print(&format!(
                "{} | {} | {} | {}\n",
                left(&code, 12),
                left(&regs.get(i).unwrap_or(0).to_string(), 18),
                left(&self.price_now(&code), 12),
                left(&fixed(subtotals.get(i).unwrap_or(0.0), 2), 8)
            ));
        }
        println(dash);
        print(&format!(
            "{} {}\n",
            right("Total:", 50),
            fixed(total_tuition, 2)
        ));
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
            fixed(unpaid_amount, 2)
        ));
        println("----------------------------------------------");
        println(&format!(
            "  Total Tuition Fee      : ${}",
            fixed(total_tuition, 2)
        ));
        println("");
        println("[============================= END of Report =============================]");
    }

    /// The price of a course, or `-` for one that is not there any more.
    fn price_now(&self, course_code: &str) -> String {
        for c in self.course_list.iter() {
            if c.borrow().course_code == course_code {
                return fixed(c.borrow().price, 2);
            }
        }
        "-".to_string()
    }
}

// ======================================================= Subsystem

pub struct StudentRegistrationManagementSubsystem {
    menu: Menu,
    student_management: StudentManagement,
    student_courses_management: StudentCoursesManagement,
    report: Report,
}

impl StudentRegistrationManagementSubsystem {
    pub fn new(d: University) -> Self {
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
                programme_list: d.programme_list.clone(),
                tutorial_group_list: d.tutorial_group_list,
                waiting_list_history: d.waiting_list_history,
                student_course_list: d.student_course_list.clone(),
                student_course_history: d.student_course_history.clone(),
                regis_status: d.regis_status,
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
                },
                student_list: d.student_list.clone(),
                programme_list: d.programme_list,
                course_list: d.course_list.clone(),
                student_course_list: d.student_course_list.clone(),
                student_course_history: d.student_course_history,
                faculty_list: d.faculty_list,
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
