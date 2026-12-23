//! Teaching Assignment Subsystem: the original `TeachingAssignmentSubsystem`,
//! `TutorManagement`, `CourseTutorManagement`, `TeachingAssignmentReport`
//! and their boundary classes.

use crate::choices;
use crate::entity::{
    Course, Faculty, Tutor, TutorCourseAssociation, TutorTutorialGrpAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::num::parse_int;
use crate::java::text::{left, trim, upper};
use crate::java::{print, println, DList};
use crate::ui::{self, Choice, Kind, Menu, Question};
use crate::university::University;

/// Asks for the ID of one of the choices, trimmed and upper-cased.
fn ask_id(text: &str, end: &str, choices: Vec<Choice>) -> String {
    let question = Question::new(text, end, Kind::Id).with(choices);
    upper(&trim(&question.ask()))
}

/// `getTutor` / `getTutorId`: the first tutor with the ID.
fn find_tutor(tutor_list: &DList<R<Tutor>>, tutor_id: &str) -> Option<R<Tutor>> {
    tutor_list.iter().find(|t| t.borrow().tutor_id == tutor_id)
}

/// `getTutorialGroup`: the first group with the ID.
fn get_tutorial_group(
    tutorial_group_list: &DList<R<TutorialGroup>>,
    choices: Vec<Choice>,
) -> Option<R<TutorialGroup>> {
    let group_id = ask_id("Enter Tutorial group No", " :", choices);
    tutorial_group_list
        .iter()
        .find(|g| g.borrow().group_id == group_id)
}

/// The courses of a tutor. One can be there twice, with another tutor type.
fn count_courses(tutor_course_list: &DList<R<TutorCourseAssociation>>, tutor_id: &str) -> i32 {
    let codes: DList<String> = DList::new();
    for e in tutor_course_list.iter() {
        let e = e.borrow();
        if e.tutor_id == tutor_id && !codes.contains(&e.course_code) {
            codes.add(e.course_code.clone());
        }
    }
    codes.size()
}

fn print_tutor_ids(tutor_list: &DList<R<Tutor>>) {
    for tutor in tutor_list.iter() {
        println(&tutor.borrow().tutor_id);
    }
}

/// `inputDetail`: asks until the answer is valid, and returns it in upper case.
/// `None` if the user gives up.
fn input_detail(
    question: &Question,
    invalid: &str,
    is_valid: impl Fn(&str) -> bool,
) -> Option<String> {
    loop {
        let answer = upper(&trim(&question.ask()));
        if is_valid(&answer) {
            return Some(answer);
        }
        ui::message(invalid);
        let line = ui::ask("Press 'R' to retry or ELSE to quit", ": ", Kind::Retry);
        if upper(&trim(&line)) != "R" {
            return None;
        }
    }
}

fn is_age(answer: &str) -> bool {
    parse_int(answer).is_ok_and(|age| (18..=100).contains(&age))
}

/// `TutorManagementUI.inputTutor`. `None` if the user gives up or says no.
/// Only a yes uses up an ID.
fn input_tutor() -> Option<R<Tutor>> {
    ui::heading("Tutor Details");
    let name = input_detail(
        &Question::new("Tutor Name", ": ", Kind::Text),
        "Invalid name. It can't be empty.",
        |answer| !answer.is_empty(),
    )?;
    let age = input_detail(
        &Question::new("Age (18 to 100)", ": ", Kind::Number),
        "Invalid age. Please enter a whole number from 18 to 100.",
        is_age,
    )?;
    let gender = input_detail(
        &Question::new("Gender", " (M/F): ", Kind::Value)
            .or("M", "Male")
            .or("F", "Female"),
        "Invalid gender. Please enter M or F.",
        |answer| answer == "M" || answer == "F",
    )?;
    let level = input_detail(
        &Question::new(
            "Education Level",
            " (Degree/Master/Doctorate): ",
            Kind::Value,
        )
        .or("Degree", "Degree")
        .or("Master", "Master")
        .or("Doctorate", "Doctorate"),
        "Invalid education level. Please enter Degree, Master or Doctorate.",
        |answer| answer == "DEGREE" || answer == "MASTER" || answer == "DOCTORATE",
    )?;
    let years = parse_int(&age).ok()?;
    ui::next_slide();
    if ui::confirm_ui(&Tutor::details(&name, years, &gender, &level)) {
        Some(Tutor::new(&name, years, &gender, &level))
    } else {
        None
    }
}

// ============================================ TeachingAssignmentSubsystem

pub struct TeachingAssignmentSubsystem {
    menu: Menu,
    course_tutor_management: CourseTutorManagement,
    tutor_management: TutorManagement,
    report: TeachingAssignmentReport,
}

impl TeachingAssignmentSubsystem {
    pub fn new(data: University) -> Self {
        Self {
            menu: Menu::of(
                "Teaching Assignment Management",
                &["Tutor Management", "Course Tutor Management", "Report", "Exit"],
            ),
            course_tutor_management: CourseTutorManagement {
                menu: Menu::of(
                    "Teaching Assignment Management | Course Tutor Management",
                    &[
                        "Assign tutor to courses",
                        "Add tutor to a tutorial group for a course",
                        "Search tutor for a course",
                        "List tutors and tutorial groups for a course",
                        "Exit",
                    ],
                ),
                sub_menu3: Menu::of(
                    "Teaching Assignment Management | Course Tutor Management | Search / List tutor for a course",
                    &[
                        "Search tutor by course Id",
                        "List all tutor added in courses",
                        "Exit",
                    ],
                ),
                tutor_list: data.tutor_list.clone(),
                tutor_course_list: data.tutor_course_list.clone(),
                tutorial_grp_course_list: data.tutorial_grp_course_list.clone(),
                tutorial_group_list: data.tutorial_group_list.clone(),
                course_list: data.course_list,
                faculty_list: data.faculty_list,
            },
            tutor_management: TutorManagement {
                menu: Menu::of(
                    "Teaching Assignment Management | Tutor Management",
                    &[
                        "Add tutorial Groups to tutor",
                        "List tutorial Groups and tutor",
                        "Search/List Courses by tutor Id",
                        "Filter Tutor",
                        "Add tutor",
                        "Remove tutor",
                        "Exit",
                    ],
                ),
                sub_menu3: Menu::of(
                    "Teaching Assignment Management | Tutor Management | Search/List Courses by tutor Id",
                    &[
                        "Search Course by tutor id",
                        "List Course for each tutor",
                        "Exit",
                    ],
                ),
                sub_menu4: Menu::of(
                    "Teaching Assignment Management | Tutor Management | Filter Tutor",
                    &[
                        "Display all tutor details",
                        "Filter by tutor id",
                        "Filter by tutor name",
                        "Filter by tutor age",
                        "Filter by tutor gender",
                        "Filter by tutor education level",
                        "Exit",
                    ],
                ),
                tutor_list: data.tutor_list.clone(),
                tutorial_group_list: data.tutorial_group_list,
                tutorial_grps_tutor_list: data.tutorial_grps_tutor_list.clone(),
                tutor_course_list: data.tutor_course_list.clone(),
                tutorial_grp_course_list: data.tutorial_grp_course_list,
            },
            report: TeachingAssignmentReport {
                menu: Menu::of(
                    "Teaching Assignment Management | Teaching Assignment Management Report",
                    &[
                        "Tutor Course Association Summary Report",
                        "Tutor workload summary report",
                        "Exit",
                    ],
                ),
                tutor_list: data.tutor_list,
                tutor_course_list: data.tutor_course_list,
                tutorial_grps_tutor_list: data.tutorial_grps_tutor_list,
            },
        }
    }

    pub fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.tutor_management.run(),
                2 => self.course_tutor_management.run(),
                3 => self.report.run(),
                4 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }
}

// ========================================================= TutorManagement

struct TutorManagement {
    menu: Menu,
    sub_menu3: Menu,
    sub_menu4: Menu,
    tutor_list: DList<R<Tutor>>,
    tutorial_group_list: DList<R<TutorialGroup>>,
    tutorial_grps_tutor_list: DList<R<TutorTutorialGrpAssociation>>,
    tutor_course_list: DList<R<TutorCourseAssociation>>,
    tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
}

impl TutorManagement {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => {
                    if self.has_tutors() {
                        self.assign_tutorial_grps_tutor();
                    }
                }
                2 => {
                    ui::next_slide();
                    self.display_tutorial_grp_tutor_list();
                }
                3 => {
                    if self.has_tutors() {
                        self.search_courses();
                    }
                }
                4 => {
                    if self.has_tutors() {
                        self.filter_tutor();
                    }
                }
                5 => self.add_tutor(),
                6 => {
                    if self.has_tutors() {
                        self.remove_tutor();
                    }
                }
                7 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    /// Says so if there are no tutors.
    fn has_tutors(&self) -> bool {
        if self.tutor_list.is_empty() {
            ui::next_slide();
            ui::message("No tutors in the list.");
            return false;
        }
        true
    }

    fn assign_tutorial_grps_tutor(&self) {
        ui::next_slide();
        println("\nTutor List Contents:");
        print_tutor_ids(&self.tutor_list);
        let tutor_id = ask_id("Enter Tutor Id", " :", choices::tutors(&self.tutor_list));
        let Some(check_tutor) = find_tutor(&self.tutor_list, &tutor_id) else {
            ui::next_slide();
            ui::message("This tutor does not exist.");
            return;
        };
        let check_tutor_id = check_tutor.borrow().tutor_id.clone();
        let mut exit = false;
        while !exit {
            println("\nList tutorial group Contents:");
            for group in self.tutorial_group_list.iter() {
                println(&group.borrow().group_id);
            }
            let mut taken = Vec::new();
            for association in self.tutorial_grps_tutor_list.iter() {
                let a = association.borrow();
                if a.tutor_id == check_tutor_id {
                    taken.push(a.group_id.clone());
                }
            }
            let groups = choices::without(choices::groups(&self.tutorial_group_list), &taken);
            let Some(check_group) = get_tutorial_group(&self.tutorial_group_list, groups) else {
                ui::next_slide();
                ui::message("This Tutorial Group does not exist.");
                exit = true;
                continue;
            };
            let check_group_id = check_group.borrow().group_id.clone();
            let already_assigned = self.tutorial_grps_tutor_list.iter().any(|a| {
                let a = a.borrow();
                a.tutor_id == check_tutor_id && a.group_id == check_group_id
            });
            if already_assigned {
                ui::next_slide();
                ui::message("This tutor is already assigned to this tutorial group.");
                ui::next_slide();
            } else {
                let association =
                    TutorTutorialGrpAssociation::new(&check_group_id, &check_tutor_id);
                ui::next_slide();
                let details = association.borrow().details();
                if ui::confirm_ui(&details) {
                    self.tutorial_grps_tutor_list.add(association);
                    exit = !ui::confirm_ui(
                        "Do you want to assign more tutorial groups to this tutor?",
                    );
                } else {
                    ui::message("Assign tutor cancelled.");
                    exit = true;
                }
            }
        }
    }

    fn display_tutorial_grp_tutor_list(&self) {
        let list = &self.tutorial_grps_tutor_list;
        if list.is_empty() {
            ui::message("No tutorial groups added to tutor.");
            return;
        }
        ui::title("List of tutorial groups added to tutor");
        for i in 0..list.size() {
            let Some(check_tutor) = list.get(i) else {
                continue;
            };
            let current_tutor_id = check_tutor.borrow().tutor_id.clone();
            let already_printed = (0..i)
                .filter_map(|j| list.get(j))
                .any(|a| a.borrow().tutor_id == current_tutor_id);
            if !already_printed {
                println(&format!("\nTutor ID: {current_tutor_id}"));
                println("-------------------");
                println("Tutorial Group:");
                for a in list.iter() {
                    let a = a.borrow();
                    if a.tutor_id == current_tutor_id {
                        println(&format!("- {}", a.group_id));
                    }
                }
            }
        }
    }

    fn search_courses(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu3.display_and_get_choice() {
                1 => {
                    ui::next_slide();
                    println("\nTutor List Contents:");
                    print_tutor_ids(&self.tutor_list);
                    let tutor_id =
                        ask_id("Enter Tutor Id", ": ", choices::tutors(&self.tutor_list));
                    let courses: Vec<R<TutorCourseAssociation>> = self
                        .tutor_course_list
                        .iter()
                        .filter(|c| c.borrow().tutor_id == tutor_id)
                        .collect();
                    if courses.is_empty() {
                        ui::next_slide();
                        ui::message("No courses found for the specified tutor.");
                    } else {
                        for course in courses {
                            let c = course.borrow();
                            println(&format!("\nCourse Code: {}", c.course_code));
                            println(&format!("Tutor Type: {}", c.tutor_type));
                            println("");
                        }
                    }
                }
                2 => {
                    ui::next_slide();
                    self.list_courses_each_tutor();
                }
                3 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn list_courses_each_tutor(&self) {
        let list = &self.tutor_course_list;
        if list.is_empty() {
            ui::message("No tutors added to courses.");
            return;
        }
        ui::title("List of tutors added to courses");
        for i in 0..list.size() {
            let Some(check_tutor) = list.get(i) else {
                continue;
            };
            let current_tutor_id = check_tutor.borrow().tutor_id.clone();
            let already_printed = (0..i)
                .filter_map(|j| list.get(j))
                .any(|a| a.borrow().tutor_id == current_tutor_id);
            if !already_printed {
                println(&format!("\nTutor ID: {current_tutor_id}"));
                println("Courses:");
                println("-------------------");
                for a in list.iter() {
                    let a = a.borrow();
                    if a.tutor_id == current_tutor_id {
                        println(&format!("- {}    - {}", a.course_code, a.tutor_type));
                    }
                }
            }
        }
    }

    fn filter_tutor(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu4.display_and_get_choice() {
                1 => display_filter_tutor(&self.tutor_list),
                2 => {
                    let tutors = choices::tutors(&self.tutor_list);
                    let tutor_id = ask_id("Enter tutor Id", ": ", tutors);
                    self.show_filtered(|t| t.tutor_id == tutor_id);
                }
                3 => {
                    let names = choices::tutor_names(&self.tutor_list);
                    let tutor_name = ask_id("Enter tutor Name", " (with space): ", names);
                    self.show_filtered(|t| t.tutor_name == tutor_name);
                }
                4 => {
                    let input = ui::ask("Enter tutor age", ": ", Kind::Number);
                    let tutor_age = parse_int(&trim(&input)).ok();
                    self.show_filtered(|t| Some(t.tutor_age) == tutor_age);
                }
                5 => {
                    let question = Question::new("Enter tutor gender", ": ", Kind::Value)
                        .or("M", "Male")
                        .or("F", "Female");
                    let gender = trim(&upper(&question.ask()));
                    self.show_filtered(|t| t.gender == gender);
                }
                6 => {
                    let question =
                        Question::new("Enter tutor education background", ": ", Kind::Value)
                            .with(choices::education_levels(&self.tutor_list));
                    let level = trim(&upper(&question.ask()));
                    self.show_filtered(|t| t.education_level == level);
                }
                7 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    /// Builds the filtered list, then `UI.nextSlide()` and the table.
    fn show_filtered(&self, keep: impl Fn(&Tutor) -> bool) {
        let filtered: DList<R<Tutor>> = DList::new();
        for tutor in self.tutor_list.iter() {
            if keep(&tutor.borrow()) {
                filtered.add(tutor.clone());
            }
        }
        ui::next_slide();
        display_filter_tutor(&filtered);
    }

    fn add_tutor(&self) {
        ui::next_slide();
        let Some(tutor) = input_tutor() else {
            ui::message("Add tutor cancelled.");
            return;
        };
        let tutor_id = tutor.borrow().tutor_id.clone();
        self.tutor_list.add(tutor);
        ui::message(&format!("Tutor {tutor_id} added."));
    }

    fn remove_tutor(&self) {
        ui::next_slide();
        display_filter_tutor(&self.tutor_list);
        let tutor_id = ask_id("Enter Tutor Id", " :", choices::tutors(&self.tutor_list));
        ui::next_slide();
        let Some(tutor) = find_tutor(&self.tutor_list, &tutor_id) else {
            ui::message("This tutor does not exist.");
            return;
        };
        let question = format!(
            "Tutor {tutor_id}, {}, will be removed.\n{} course(s) and {} tutorial group(s) will lose this tutor.",
            tutor.borrow().tutor_name,
            count_courses(&self.tutor_course_list, &tutor_id),
            self.count_groups(&tutor_id)
        );
        if !ui::confirm_removal_ui(&question) {
            ui::message("Remove tutor cancelled.");
            return;
        }
        self.remove_links(&tutor_id);
        self.tutor_list.remove(self.tutor_list.position_of(&tutor));
        ui::message(&format!("Tutor {tutor_id} removed."));
    }

    /// The groups that have the tutor, for a course or without one.
    fn count_groups(&self, tutor_id: &str) -> i32 {
        let group_ids: DList<String> = DList::new();
        for e in self.tutorial_grps_tutor_list.iter() {
            let e = e.borrow();
            if e.tutor_id == tutor_id && !group_ids.contains(&e.group_id) {
                group_ids.add(e.group_id.clone());
            }
        }
        for e in self.tutorial_grp_course_list.iter() {
            let e = e.borrow();
            if e.tutor_id.as_deref() == Some(tutor_id) && !group_ids.contains(&e.group_id) {
                group_ids.add(e.group_id.clone());
            }
        }
        group_ids.size()
    }

    /// A group keeps its courses, and can get another tutor for them.
    fn remove_links(&self, tutor_id: &str) {
        for e in self.tutor_course_list.iter() {
            if e.borrow().tutor_id == tutor_id {
                self.tutor_course_list
                    .remove(self.tutor_course_list.position_of(&e));
            }
        }
        for e in self.tutorial_grps_tutor_list.iter() {
            if e.borrow().tutor_id == tutor_id {
                self.tutorial_grps_tutor_list
                    .remove(self.tutorial_grps_tutor_list.position_of(&e));
            }
        }
        for e in self.tutorial_grp_course_list.iter() {
            let mut e = e.borrow_mut();
            if e.tutor_id.as_deref() == Some(tutor_id) {
                e.tutor_id = None;
            }
        }
    }
}

/// `TutorManagementUI.displayFilterTutor`.
fn display_filter_tutor(tutor_list: &DList<R<Tutor>>) {
    if tutor_list.is_empty() {
        ui::message("Not Match.");
        return;
    }
    println("| Tutor ID | Name                      | Age | Gender | Education Level |");
    println(" -----------------------------------------------------------------------");
    for tutor in tutor_list.iter() {
        let t = tutor.borrow();
        println(&format!(
            "| {} | {} | {} | {} | {} |",
            left(&t.tutor_id, 8),
            left(&ui::truncate_string(&t.tutor_name, 25), 25),
            left(&t.tutor_age.to_string(), 3),
            left(&t.gender, 6),
            left(&t.education_level, 15)
        ));
    }
}

// =================================================== CourseTutorManagement

struct CourseTutorManagement {
    menu: Menu,
    sub_menu3: Menu,
    tutor_list: DList<R<Tutor>>,
    tutor_course_list: DList<R<TutorCourseAssociation>>,
    tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
    tutorial_group_list: DList<R<TutorialGroup>>,
    course_list: DList<R<Course>>,
    faculty_list: DList<R<Faculty>>,
}

impl CourseTutorManagement {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.assign_tutor_to_course(),
                2 => self.assign_tutor_to_tut_grp(),
                3 => {
                    if self.tutor_course_list.is_empty() {
                        ui::next_slide();
                        ui::message("No tutors added to courses.");
                    } else {
                        self.search_tutor_course();
                    }
                }
                4 => {
                    ui::next_slide();
                    self.display_tutorial_grp_course_list();
                }
                5 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn assign_tutor_to_course(&self) {
        if self.tutor_list.is_empty() || self.course_list.is_empty() {
            ui::next_slide();
            ui::message("No tutor or course in the system.");
            return;
        }
        ui::next_slide();
        ui::title("Tutor List Contents:");
        print_tutor_ids(&self.tutor_list);
        let tutor_id = ask_id("Enter tutor Id", " :", choices::tutors(&self.tutor_list));
        let Some(check_tutor) = find_tutor(&self.tutor_list, &tutor_id) else {
            ui::next_slide();
            ui::message("Tutor not exist.");
            return;
        };
        ui::next_slide();
        ui::title("Course List Contents:");
        for course in self.course_list.iter() {
            println(&course.borrow().course_code);
        }
        let tid = check_tutor.borrow().tutor_id.clone();
        let mut taken = Vec::new();
        for association in self.tutor_course_list.iter() {
            let a = association.borrow();
            if a.tutor_id == tid {
                taken.push(a.course_code.clone());
            }
        }
        let courses = choices::without(choices::courses(&self.course_list), &taken);
        let course_id = ask_id("Enter course Id", " :", courses);
        let Some(check_course) = self
            .course_list
            .iter()
            .find(|c| c.borrow().course_code == course_id)
        else {
            ui::next_slide();
            ui::message("This course does not exist.");
            return;
        };
        let code = check_course.borrow().course_code.clone();
        if self.teaches(&tid, &code) {
            ui::next_slide();
            ui::message("This tutor is already assigned to this course.");
            return;
        }
        let question = Question::new(
            "Enter Tutor Type",
            " (Lecture/Tutorial/Practical): ",
            Kind::Value,
        )
        .or("Lecture", "Lecture")
        .or("Tutorial", "Tutorial")
        .or("Practical", "Practical");
        let tutor_type = loop {
            let tutor_type = upper(&trim(&question.ask()));
            if tutor_type == "LECTURE" || tutor_type == "TUTORIAL" || tutor_type == "PRACTICAL" {
                break tutor_type;
            }
            ui::note(
                "Invalid tutor type. Please enter either 'Lecture', 'Tutorial', or 'Practical'.",
            );
        };
        let add_tutor_course = TutorCourseAssociation::new(&tid, &code, &tutor_type);
        ui::next_slide();
        let details = add_tutor_course.borrow().details();
        if ui::confirm_ui(&details) {
            self.tutor_course_list.add(add_tutor_course);
        } else {
            ui::next_slide();
            ui::message("Assign tutor cancelled.");
        }
    }

    fn assign_tutor_to_tut_grp(&self) {
        if self.tutor_list.is_empty() {
            ui::next_slide();
            ui::message("No tutors in the list.");
            return;
        }
        if self.tutorial_group_list.is_empty() {
            ui::next_slide();
            ui::message("No tutorial group in the list.");
            return;
        }
        let need_tutor = DList::new();
        for group in self.tutorial_group_list.iter() {
            let without_tutor = self.courses_without_tutor(&group);
            if !self.those_with_teacher(&without_tutor).is_empty() {
                need_tutor.add(group);
            }
        }
        if need_tutor.is_empty() {
            ui::next_slide();
            ui::message("No tutor has a course that a group still needs.");
            return;
        }
        ui::next_slide();
        self.display_tutorial_grp_course_list();
        let groups = choices::groups(&need_tutor);
        let Some(group) = get_tutorial_group(&self.tutorial_group_list, groups) else {
            ui::next_slide();
            ui::message("Tutorial group not found.");
            return;
        };
        let (group_id, programme_id) = {
            let g = group.borrow();
            (g.group_id.clone(), g.programme_id.clone())
        };
        let without_tutor = self.courses_without_tutor(&group);
        if without_tutor.is_empty() {
            ui::next_slide();
            if self.courses_of(&programme_id).is_empty() {
                ui::message(&format!("Programme {programme_id} has no courses yet."));
            } else {
                ui::message("Every course of this group has a tutor.");
            }
            return;
        }
        let with_teacher = self.those_with_teacher(&without_tutor);
        if with_teacher.is_empty() {
            ui::next_slide();
            ui::message("No tutor has a course that this group still needs.");
            return;
        }
        ui::next_slide();
        ui::title("List tutor course Contents:");
        println("Tutor id         Course code");
        for tutor_course in self.tutor_course_list.iter() {
            let tc = tutor_course.borrow();
            println(&format!("{}               {}", tc.tutor_id, tc.course_code));
        }
        ui::next_slide();
        ui::title(&format!("Courses of {group_id} without a tutor"));
        for code in without_tutor.iter() {
            if self.has_teacher(&code) {
                println(&code);
            } else {
                println(&format!("{code} (no tutor has this course yet)"));
            }
        }
        let courses = choices::courses_with(&with_teacher, &self.course_list);
        let course_code = ask_id("Enter Course Code", ": ", courses);
        if !without_tutor.contains(&course_code) {
            ui::next_slide();
            ui::message(&self.why_not(&course_code, &group_id, &programme_id));
            return;
        }
        if !self.has_teacher(&course_code) {
            ui::next_slide();
            ui::message("No tutor has this course yet.");
            return;
        }
        let teachers = DList::new();
        for tutor in self.tutor_list.iter() {
            if self.teaches(&tutor.borrow().tutor_id, &course_code) {
                teachers.add(tutor.clone());
            }
        }
        let tutor_id = ask_id("Enter Tutor Id", ": ", choices::tutors(&teachers));
        if !self.teaches(&tutor_id, &course_code) {
            ui::next_slide();
            ui::message("This tutor is invalid for this course.");
            return;
        }
        let with_tutor =
            TutorialGrpCourseAssociation::new(&group_id, &course_code, Some(&tutor_id));
        ui::next_slide();
        let details = with_tutor.borrow().details();
        if !ui::confirm_ui(&details) {
            ui::message("Assign tutor cancelled.");
            return;
        }
        self.tutorial_grp_course_list.add(with_tutor);
        self.remove_row_without_tutor(&group_id, &course_code);
    }

    fn teaches(&self, tutor_id: &str, course_code: &str) -> bool {
        self.tutor_course_list.iter().any(|e| {
            let e = e.borrow();
            e.course_code == course_code && e.tutor_id == tutor_id
        })
    }

    fn has_teacher(&self, course_code: &str) -> bool {
        self.tutor_course_list
            .iter()
            .any(|e| e.borrow().course_code == course_code)
    }

    /// Those of the courses that some tutor has.
    fn those_with_teacher(&self, course_codes: &DList<String>) -> DList<String> {
        let found = DList::new();
        for code in course_codes.iter() {
            if self.has_teacher(&code) {
                found.add(code);
            }
        }
        found
    }

    /// The codes of the courses that a programme has, each once.
    fn courses_of(&self, programme_id: &str) -> DList<String> {
        let codes = DList::new();
        for faculty in self.faculty_list.iter() {
            let f = faculty.borrow();
            for link in f.programme_course_list.iter() {
                let link = link.borrow();
                if link.programme_id == programme_id && !codes.contains(&link.course_code) {
                    codes.add(link.course_code.clone());
                }
            }
        }
        codes
    }

    /// The codes of the courses that a group needs a tutor for: its rows
    /// without one, then the courses of its programme that it has no row for.
    fn courses_without_tutor(&self, group: &R<TutorialGroup>) -> DList<String> {
        let group = group.borrow();
        let without_tutor = DList::new();
        let with_tutor = DList::new();
        for row in self.tutorial_grp_course_list.iter() {
            let row = row.borrow();
            if row.group_id != group.group_id {
                continue;
            }
            let codes = if row.tutor_id.is_none() {
                &without_tutor
            } else {
                &with_tutor
            };
            if !codes.contains(&row.course_code) {
                codes.add(row.course_code.clone());
            }
        }
        for code in self.courses_of(&group.programme_id).iter() {
            if !without_tutor.contains(&code) && !with_tutor.contains(&code) {
                without_tutor.add(code);
            }
        }
        without_tutor
    }

    /// Why a course that is not among those without a tutor can't get one.
    fn why_not(&self, course_code: &str, group_id: &str, programme_id: &str) -> String {
        for row in self.tutorial_grp_course_list.iter() {
            let row = row.borrow();
            if row.group_id == group_id && row.course_code == course_code {
                let tutor_id = row.tutor_id.as_deref().unwrap_or("null");
                return format!("This course already has a tutor in this group: {tutor_id}.");
            }
        }
        format!("This course is not in programme {programme_id}.")
    }

    fn remove_row_without_tutor(&self, group_id: &str, course_code: &str) {
        let list = &self.tutorial_grp_course_list;
        for e in list.iter() {
            let found = {
                let e = e.borrow();
                e.tutor_id.is_none() && e.group_id == group_id && e.course_code == course_code
            };
            if found {
                list.remove(list.position_of(&e));
                return;
            }
        }
    }

    fn search_tutor_course(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu3.display_and_get_choice() {
                1 => {
                    ui::title("List course code contents:");
                    let list = &self.tutor_course_list;
                    let codes = DList::new();
                    for i in 0..list.size() {
                        let Some(current) = list.get(i) else {
                            continue;
                        };
                        let current_course_code = current.borrow().course_code.clone();
                        let already_printed = (0..i)
                            .filter_map(|j| list.get(j))
                            .any(|a| a.borrow().course_code == current_course_code);
                        if !already_printed {
                            println(&current_course_code);
                            codes.add(current_course_code);
                        }
                    }
                    let courses = choices::courses_with(&codes, &self.course_list);
                    let course_code = ask_id("Enter Course Code", ": ", courses);
                    let tutor_course: Vec<R<TutorCourseAssociation>> = list
                        .iter()
                        .filter(|t| t.borrow().course_code == course_code)
                        .collect();
                    ui::next_slide();
                    if tutor_course.is_empty() {
                        ui::message("No tutors found for the specified course.");
                    } else {
                        for tutor in tutor_course {
                            let t = tutor.borrow();
                            println(&format!("Tutor Id: {}", t.tutor_id));
                            println(&format!("Tutor Type: {}", t.tutor_type));
                            println("");
                        }
                    }
                }
                2 => {
                    ui::next_slide();
                    self.display_tutor_course_list();
                }
                3 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn display_tutor_course_list(&self) {
        let list = &self.tutor_course_list;
        if list.is_empty() {
            ui::message("No tutors added to courses.");
            return;
        }
        ui::title("List of tutors added to courses");
        println("Tutor ID    Course Codes");
        for i in 0..list.size() {
            let Some(current) = list.get(i) else {
                continue;
            };
            let tutor_id = current.borrow().tutor_id.clone();
            let already_printed = (0..i)
                .filter_map(|j| list.get(j))
                .any(|a| a.borrow().tutor_id == tutor_id);
            if !already_printed {
                print(&format!("{tutor_id}       "));
                let codes: Vec<String> = list
                    .iter()
                    .filter(|tc| tc.borrow().tutor_id == tutor_id)
                    .map(|tc| tc.borrow().course_code.clone())
                    .collect();
                println(&codes.join(", "));
            }
        }
    }

    fn display_tutorial_grp_course_list(&self) {
        let list = &self.tutorial_grp_course_list;
        if list.is_empty() {
            ui::message("No tutor added in a courses.");
            return;
        }
        ui::title("List of tutor added in courses");
        println("Course          Tutorial Group       Tutor Id");
        for a in list.iter() {
            let a = a.borrow();
            println(&format!(
                "{}             {}                   {}",
                a.course_code,
                a.group_id,
                a.tutor_id.as_deref().unwrap_or("-")
            ));
        }
    }
}

// ================================================ TeachingAssignmentReport

struct TeachingAssignmentReport {
    menu: Menu,
    tutor_list: DList<R<Tutor>>,
    tutor_course_list: DList<R<TutorCourseAssociation>>,
    tutorial_grps_tutor_list: DList<R<TutorTutorialGrpAssociation>>,
}

impl TeachingAssignmentReport {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => {
                    self.display_tutor_course_association_summary();
                    ui::press_to_cont();
                }
                2 => {
                    self.display_tutor_performance_report();
                    ui::press_to_cont();
                }
                3 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn display_tutor_course_association_summary(&self) {
        println("\n|--------------- Tutor-Course Association Summary ---------------|\n");
        println("List of Tutors and Courses:");
        for tutor in self.tutor_list.iter() {
            let tid = tutor.borrow().tutor_id.clone();
            println(&format!("Tutor ID: {tid}"));
            println("-----------------------");
            println("Courses:");
            for e in self.tutor_course_list.iter() {
                let e = e.borrow();
                if e.tutor_id == tid {
                    println(&format!("- {} ({})", e.course_code, e.tutor_type));
                }
            }
            println("");
        }
        let total_tutors = self.tutor_list.size();
        let course_codes: DList<String> = DList::new();
        for e in self.tutor_course_list.iter() {
            let code = e.borrow().course_code.clone();
            if !course_codes.contains(&code) {
                course_codes.add(code);
            }
        }
        let total_courses = course_codes.size();
        println("\n======================================================");
        println("--- Tutor Statistics ---");
        println(&format!("Total Tutors: {total_tutors}"));
        println(&format!("Total Courses: {total_courses}"));
        println("\nCourse Coverage Analysis:");
        println("Courses Covered by Tutors:");
        let list = &self.tutor_course_list;
        for i in 0..list.size() {
            let Some(current) = list.get(i) else {
                continue;
            };
            let course_code = current.borrow().course_code.clone();
            let already_printed = (0..i)
                .filter_map(|j| list.get(j))
                .any(|a| a.borrow().course_code == course_code);
            if !already_printed {
                let tutors: DList<String> = DList::new();
                for e in list.iter() {
                    let e = e.borrow();
                    if e.course_code == course_code && !tutors.contains(&e.tutor_id) {
                        tutors.add(e.tutor_id.clone());
                    }
                }
                let coverage = tutors.size();
                println(&format!("-> {course_code}, Tutors Assigned: {coverage}"));
            }
        }
        println("=======================================================");
    }

    fn display_tutor_performance_report(&self) {
        println("\n|--------------- Tutor Performance Analysis ---------------|\n");
        println("=========================================================\n");
        for tutor in self.tutor_list.iter() {
            let (tutor_id, tutor_name) = {
                let t = tutor.borrow();
                (t.tutor_id.clone(), t.tutor_name.clone())
            };
            println(&format!("Tutor ID: {tutor_id}"));
            println(&format!("Tutor Name: {tutor_name}"));
            let courses_assigned = count_courses(&self.tutor_course_list, &tutor_id);
            println(&format!("Number of Courses Assigned: {courses_assigned}"));
            let groups_assigned = self
                .tutorial_grps_tutor_list
                .iter()
                .filter(|a| a.borrow().tutor_id == tutor_id)
                .count();
            println(&format!(
                "Number of Tutorial Groups Assigned: {groups_assigned}"
            ));
            println("\n=========================================================\n");
        }
    }
}
