//! Teaching Assignment Subsystem: the original `TeachingAssignmentSubsystem`,
//! `TutorManagement`, `CourseTutorManagement`, `TeachingAssignmentReport`
//! and their boundary classes.
//!
//! Every input method of these boundary classes opens its own
//! `new Scanner(System.in)`, so each one here does too.

use crate::entity::{
    Course, Tutor, TutorCourseAssociation, TutorTutorialGrpAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::num::parse_int;
use crate::java::text::{left, trim, upper};
use crate::java::{print, println, DList, Scanner};
use crate::ui::{self, Menu};

/// The lists `Tester.main` hands to `new TeachingAssignmentSubsystem(...)`.
pub struct TasData {
    pub tutor_list: DList<R<Tutor>>,
    pub tutor_course_list: DList<R<TutorCourseAssociation>>,
    pub tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
    pub tutorial_grps_tutor_list: DList<R<TutorTutorialGrpAssociation>>,
    pub tutorial_group_list: DList<R<TutorialGroup>>,
    pub course_list: DList<R<Course>>,
}

/// Reads one line from a fresh scanner, trimmed and upper-cased.
fn prompt_id(prompt: &str) -> String {
    let mut scanner = Scanner::new();
    print(prompt);
    upper(&trim(&scanner.next_line()))
}

/// `getTutor` / `getTutorId`: the first tutor with the ID.
fn find_tutor(tutor_list: &DList<R<Tutor>>, tutor_id: &str) -> Option<R<Tutor>> {
    tutor_list.iter().find(|t| t.borrow().tutor_id == tutor_id)
}

/// `getTutorialGroup`: the first group with the ID.
fn get_tutorial_group(tutorial_group_list: &DList<R<TutorialGroup>>) -> Option<R<TutorialGroup>> {
    let group_id = prompt_id("Enter Tutorial group No :");
    tutorial_group_list
        .iter()
        .find(|g| g.borrow().group_id == group_id)
}

fn print_tutor_ids(tutor_list: &DList<R<Tutor>>) {
    for tutor in tutor_list.iter() {
        println(&tutor.borrow().tutor_id);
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
    pub fn new(data: TasData) -> Self {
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
                tutorial_grp_course_list: data.tutorial_grp_course_list,
                tutorial_group_list: data.tutorial_group_list.clone(),
                course_list: data.course_list,
            },
            tutor_management: TutorManagement {
                menu: Menu::of(
                    "Teaching Assignment Management | Tutor Management",
                    &[
                        "Add tutorial Groups to tutor",
                        "List tutorial Groups and tutor",
                        "Search/List Courses by tutor Id",
                        "Filter Tutor",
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
}

impl TutorManagement {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.assign_tutorial_grps_tutor(),
                2 => {
                    ui::next_slide();
                    self.display_tutorial_grp_tutor_list();
                }
                3 => self.search_courses(),
                4 => self.filter_tutor(),
                5 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn assign_tutorial_grps_tutor(&self) {
        ui::next_slide();
        println("\nTutor List Contents:");
        print_tutor_ids(&self.tutor_list);
        let tutor_id = prompt_id("Enter Tutor Id :");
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
            let Some(check_group) = get_tutorial_group(&self.tutorial_group_list) else {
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
                    let tutor_id = prompt_id("Enter Tutor Id: ");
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
                    let mut scanner = Scanner::new();
                    print("Enter tutor Id: ");
                    let tutor_id = trim(&upper(&scanner.next_line()));
                    self.show_filtered(|t| t.tutor_id == tutor_id);
                }
                3 => {
                    let mut scanner = Scanner::new();
                    print("Enter tutor Name (with space): ");
                    let tutor_name = trim(&upper(&scanner.next_line()));
                    self.show_filtered(|t| t.tutor_name == tutor_name);
                }
                4 => {
                    let mut scanner = Scanner::new();
                    print("Enter tutor age: ");
                    let tutor_age = parse_int(&trim(&scanner.next_line())).ok();
                    self.show_filtered(|t| Some(t.tutor_age) == tutor_age);
                }
                5 => {
                    let mut scanner = Scanner::new();
                    print("Enter tutor gender: ");
                    let gender = trim(&upper(&scanner.next_line()));
                    self.show_filtered(|t| t.gender == gender);
                }
                6 => {
                    let mut scanner = Scanner::new();
                    print("Enter tutor education background: ");
                    let level = trim(&upper(&scanner.next_line()));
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
            left(&t.tutor_name, 25),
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
}

impl CourseTutorManagement {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.assign_tutor_to_course(),
                2 => self.assign_tutor_to_tut_grp(),
                3 => self.search_tutor_course(),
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
        let tutor_id = prompt_id("Enter tutor Id :");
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
        let course_id = prompt_id("Enter course Id :");
        let Some(check_course) = self
            .course_list
            .iter()
            .find(|c| c.borrow().course_code == course_id)
        else {
            ui::next_slide();
            ui::message("This course does not exist.");
            return;
        };
        let tid = check_tutor.borrow().tutor_id.clone();
        let code = check_course.borrow().course_code.clone();
        let already_assigned = self.tutor_course_list.iter().any(|e| {
            let e = e.borrow();
            e.course_code == code && e.tutor_id == tid
        });
        if already_assigned {
            ui::next_slide();
            ui::message("This tutor is already assigned to this course.");
            return;
        }
        let mut scanner = Scanner::new();
        let tutor_type = loop {
            print("Enter Tutor Type (Lecture/Tutorial/Practical): ");
            let tutor_type = upper(&trim(&scanner.next_line()));
            if tutor_type == "LECTURE" || tutor_type == "TUTORIAL" || tutor_type == "PRACTICAL" {
                break tutor_type;
            }
            println(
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
        if self.tutorial_grp_course_list.is_empty() {
            ui::next_slide();
            ui::message("No tutorial group in the list.");
            return;
        }
        ui::next_slide();
        self.display_tutorial_grp_course_list();
        let Some(selected_group) = get_tutorial_group(&self.tutorial_group_list) else {
            ui::next_slide();
            ui::message("Tutorial group not found.");
            return;
        };
        ui::next_slide();
        ui::title("List tutor course Contents:");
        println("Tutor id         Course code");
        for tutor_course in self.tutor_course_list.iter() {
            let tc = tutor_course.borrow();
            println(&format!("{}               {}", tc.tutor_id, tc.course_code));
        }
        let gid = selected_group.borrow().group_id.clone();
        let without_tutor: Vec<R<TutorialGrpCourseAssociation>> = self
            .tutorial_grp_course_list
            .iter()
            .filter(|e| {
                let e = e.borrow();
                e.tutor_id.is_none() && e.group_id == gid
            })
            .collect();
        if without_tutor.is_empty() {
            ui::next_slide();
            ui::message("Invalid tutor to tutorial group assignment.");
            return;
        }
        let mut scanner = Scanner::new();
        print("Enter Course Code: ");
        let course_code = upper(&trim(&scanner.next_line()));
        print("Enter Tutor Id: ");
        let tutor_id = upper(&trim(&scanner.next_line()));
        let add_tutor_to_tut_grp =
            TutorialGrpCourseAssociation::new(&gid, &course_code, Some(&tutor_id));
        let valid_tutor = self.tutor_course_list.iter().any(|e| {
            let e = e.borrow();
            e.course_code == course_code && e.tutor_id == tutor_id
        });
        if !valid_tutor {
            ui::next_slide();
            ui::message("This tutor is invalid for this course.");
            return;
        }
        let mut add_tutor = false;
        for e in without_tutor {
            let hit = {
                let a = e.borrow();
                a.course_code == course_code && a.group_id == gid
            };
            if hit {
                ui::next_slide();
                let details = add_tutor_to_tut_grp.borrow().details();
                if ui::confirm_ui(&details) {
                    self.tutorial_grp_course_list
                        .add(add_tutor_to_tut_grp.clone());
                    self.tutorial_grp_course_list
                        .remove(self.tutorial_grp_course_list.position_of(&e));
                } else {
                    ui::message("Assign tutor cancelled.");
                }
                add_tutor = true;
                break;
            }
        }
        if !add_tutor {
            ui::next_slide();
            ui::message("Invalid tutor to tutorial group assignment.");
        }
    }

    fn search_tutor_course(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu3.display_and_get_choice() {
                1 => {
                    ui::title("List course code contents:");
                    let list = &self.tutor_course_list;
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
                        }
                    }
                    let course_code = prompt_id("Enter Course Code: ");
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
                let coverage = list
                    .iter()
                    .filter(|e| e.borrow().course_code == course_code)
                    .count();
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
            let courses_assigned = self
                .tutor_course_list
                .iter()
                .filter(|a| a.borrow().tutor_id == tutor_id)
                .count();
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
