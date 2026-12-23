//! Programme and Course Management Subsystem: the original
//! `ProgrammeCourseSubsystem`, `FacultyManagement`, `ProgrammeManagement`,
//! `CourseManagement` and their boundary classes.

use crate::choices;
use crate::code_references::CodeReferences;
use crate::entity::{Course, Faculty, Programme, ProgrammeCourseAssociation, R};
use crate::java::num::{double_to_string, parse_double, parse_int};
use crate::java::text::{eq_ignore_case, is_course_code, is_upper_letters, trim, upper};
use crate::java::{println, DList};
use crate::ui::{self, Kind, Menu, Question};
use crate::university::University;
use std::rc::Rc;

const MAX_PRICE: f64 = 100_000.0;
const PRICE_LIMITS: &str = "Price must be a number from 0 to 100000.";

/// A price from 0 to the highest one (`-0.0` becomes `0.0`).
fn parse_price(input: &str) -> Option<f64> {
    parse_double(input)
        .ok()
        .filter(|v| (0.0..=MAX_PRICE).contains(v))
        .map(f64::abs)
}

/// A credit hour count of 1 or more.
fn parse_credit_hour(input: &str) -> Option<i32> {
    parse_int(input).ok().filter(|v| *v > 0)
}

/// `material.substring(material.indexOf(":") + 1)`: everything after the
/// first colon, or the whole string when there is none (`indexOf` is -1).
fn after_colon(material: &str) -> String {
    match material.find(':') {
        Some(i) => material[i + 1..].to_string(),
        None => material.to_string(),
    }
}

/// A message that the console prints without the colour.
fn not_found(s: &str) {
    crate::java::io::show(ui::Show::Message, s, &format!("Message: {s}\n"));
}

// ================================================== ProgrammeCourseSubsystem

pub struct ProgrammeCourseSubsystem {
    menu: Menu,
    faculty_list: DList<R<Faculty>>,
    fm_list: Vec<FacultyManagement>,
}

impl ProgrammeCourseSubsystem {
    pub fn new(university: University) -> Self {
        let faculty_list = university.faculty_list.clone();
        let references = Rc::new(CodeReferences::new(university));
        let mut fm_list = Vec::new();
        for i in 0..faculty_list.size() {
            if let Some(faculty) = faculty_list.get(i) {
                fm_list.push(FacultyManagement::new(
                    faculty,
                    faculty_list.clone(),
                    references.clone(),
                ));
            }
        }
        Self {
            menu: Menu::of(
                "Faculty's Programme and Course Management | Faculty Option selection",
                &[
                    "FOCS",
                    "FOET",
                    "Course Taken By Each Faculty",
                    "Search for Course Details",
                    "Faculty Overall Report",
                    "Exit",
                ],
            ),
            faculty_list,
            fm_list,
        }
    }

    pub fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.run_faculty(0),
                2 => self.run_faculty(1),
                3 => self.show_course_taken_by_all_faculty(),
                4 => self.search_course_details(),
                5 => self.overall_report(),
                6 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    /// `fmList.get(index).run()`.
    fn run_faculty(&mut self, index: usize) {
        match self.fm_list.get_mut(index) {
            Some(fm) => fm.run(),
            None => crate::java::npe(
                "Cannot invoke \"control.FacultyManagement.run()\" because the return value of \"adt.DoublyLinkedList.get(int)\" is null",
            ),
        }
    }

    fn show_course_taken_by_all_faculty(&self) {
        ui::next_slide();
        for fm in &self.fm_list {
            let faculty = fm.faculty.borrow();
            let course_list = faculty.course_list.clone();
            if course_list.is_empty() {
                println(&format!("Faculty: {}", faculty.faculty_name));
                ui::note("No courses available.");
                ui::next_slide();
                continue;
            }
            println(&format!("Faculty: {}", faculty.faculty_name));
            ui::message("Available Courses");
            println("No      Course Code         Course Name");
            println("--------------------------------------------------------");
            for i in 0..course_list.size() {
                if let Some(course) = course_list.get(i) {
                    let c = course.borrow();
                    println(&format!(
                        "{}.      {}            {}",
                        i + 1,
                        c.course_code,
                        c.course_name
                    ));
                }
            }
            println("");
        }
        ui::press_to_cont();
    }

    fn search_course_details(&self) {
        let mut is_course_list_empty = true;
        for fm in &self.fm_list {
            if !fm.faculty.borrow().course_list.is_empty() {
                is_course_list_empty = false;
                break;
            }
        }
        if is_course_list_empty {
            ui::next_slide();
            ui::message("No courses added.");
            ui::exit();
            return;
        }
        ui::next_slide();
        println("Available Course IDs:");
        let mut question = Question::new("Enter the Course ID to view details", ":\n", Kind::Id);
        for fm in &self.fm_list {
            let course_list = fm.faculty.borrow().course_list.clone();
            for course in course_list.iter() {
                println(&format!("- {}", course.borrow().course_code));
            }
            question = question.with(choices::courses(&course_list));
        }
        let search_course_id = upper(&trim(&question.ask()));
        let mut found: Option<(R<Faculty>, R<Course>)> = None;
        for fm in &self.fm_list {
            let course_list = fm.faculty.borrow().course_list.clone();
            for c in course_list.iter() {
                if c.borrow().course_code == search_course_id {
                    found = Some((fm.faculty.clone(), c));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if let Some((course_faculty, course)) = found {
            ui::next_slide();
            ui::title("Course Details");
            let c = course.borrow();
            println(&format!("Course Code  : {}", c.course_code));
            println(&format!("Course Name  : {}", c.course_name));
            println(&format!("Course Type  : {}", c.course_type));
            println(&format!("Price        : RM{}", double_to_string(c.price)));
            println(&format!("Credit Hours : {}", c.credit_hour));
            let f = course_faculty.borrow();
            println(&format!(
                "Faculty      : {} - {}",
                f.faculty_id, f.faculty_name
            ));
            println("\nCourse Materials:");
            let mut materials_found = false;
            let prefix = format!("{}:", c.course_code);
            for material in f.course_material_list.iter() {
                if material.starts_with(&prefix) {
                    println(&format!("- {}", after_colon(&material)));
                    materials_found = true;
                }
            }
            if !materials_found {
                println("- No materials found for this course.");
            }
        } else {
            ui::next_slide();
            ui::message(&format!("Course with ID {search_course_id} not found."));
        }
    }

    fn overall_report(&self) {
        ui::next_slide();
        ui::title("      Overall Summary Report     ");
        println("------------- Faculty Summary ------------");
        println(&format!(
            " |    Total number of faculties  : {}    |",
            self.faculty_list.size()
        ));
        let mut total_programmes: i32 = 0;
        for faculty in self.faculty_list.iter() {
            total_programmes =
                total_programmes.wrapping_add(faculty.borrow().programme_list.size());
        }
        println(&format!(
            " |    Total number of programmes : {total_programmes}    |"
        ));
        let mut total_courses: i32 = 0;
        for faculty in self.faculty_list.iter() {
            total_courses = total_courses.wrapping_add(faculty.borrow().course_list.size());
        }
        println(&format!(
            " |    Total number of courses    : {total_courses}   |"
        ));
        println("------------------------------------------");
        ui::next_slide();
        ui::press_to_cont();
    }
}

// ========================================================= FacultyManagement

thread_local! {
    /// `FacultyManagement.ui`, one instance for the whole class.
    static FACULTY_MENU: Menu = Menu::of(
        "Faculty's Programme and Course Management | Option Selection",
        &["Programme Management", "Course Management", "Exit"],
    );
}

struct FacultyManagement {
    faculty: R<Faculty>,
    pm: ProgrammeManagement,
    cm: CourseManagement,
}

impl FacultyManagement {
    fn new(
        faculty: R<Faculty>,
        faculty_list: DList<R<Faculty>>,
        references: Rc<CodeReferences>,
    ) -> Self {
        Self {
            pm: ProgrammeManagement::new(faculty.clone(), faculty_list, references.clone()),
            cm: CourseManagement::new(faculty.clone(), references),
            faculty,
        }
    }

    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match FACULTY_MENU.with(Menu::display_and_get_choice) {
                1 => self.pm.run(),
                2 => self.cm.run(),
                3 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }
}

// ======================================================= ProgrammeManagement

struct ProgrammeManagement {
    menu: Menu,
    faculty: R<Faculty>,
    faculty_list: DList<R<Faculty>>,
    references: Rc<CodeReferences>,
}

impl ProgrammeManagement {
    fn new(
        faculty: R<Faculty>,
        faculty_list: DList<R<Faculty>>,
        references: Rc<CodeReferences>,
    ) -> Self {
        Self {
            references,
            menu: Menu::of(
                " Programme Management Option",
                &[
                    "Add Programme",
                    "Remove Programme",
                    "Edit Programme Details",
                    "View Programme List",
                    "Add course to programme",
                    "Remove course from programme",
                    "View Programme Course List",
                    "Programme Course Summary Report",
                    "Exit",
                ],
            ),
            faculty,
            faculty_list,
        }
    }

    fn programmes(&self) -> DList<R<Programme>> {
        self.faculty.borrow().programme_list.clone()
    }

    fn associations(&self) -> DList<R<ProgrammeCourseAssociation>> {
        self.faculty.borrow().programme_course_list.clone()
    }

    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            let choice = self.menu.display_and_get_choice();
            match choice {
                1 => self.add_programme(),
                2 => self.remove_programme(),
                3 => self.edit_programme_details(),
                4 => self.display_programme_list(),
                5 => self.add_course_to_programme(),
                6 => self.remove_course_from_programme(),
                7 => self.display_programme_course_list(),
                8 => self.programme_course_summary_report(),
                9 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn add_programme(&self) {
        let mut programme_id;
        loop {
            ui::next_slide();
            programme_id = upper(&ui::ask(
                "Enter Programme ID (Format: XXX)",
                ": ",
                Kind::Text,
            ));
            let valid = is_upper_letters(&programme_id, 3);
            if !valid {
                ui::message("Programme ID must be in the format of 3 letters without spaces.\n");
            } else {
                break;
            }
        }
        for other_faculty in self.faculty_list.iter() {
            if Rc::ptr_eq(&other_faculty, &self.faculty) {
                continue;
            }
            let list = other_faculty.borrow().programme_list.clone();
            for programme in list.iter() {
                if programme.borrow().programme_id == programme_id {
                    ui::message(&format!(
                        "A programme with this ID '{programme_id}' already exists in another faculty.\n"
                    ));
                    return;
                }
            }
        }
        for programme in self.programmes().iter() {
            if programme.borrow().programme_id == programme_id {
                ui::message(&format!(
                    "A programme with this ID '{programme_id}' already exists.\n"
                ));
                return;
            }
        }
        let name = upper(&trim(&ui::ask("Enter Programme Name", ": ", Kind::Text)));
        if name.is_empty() {
            ui::message("Programme Name cannot be empty.");
            return;
        }
        let new_programme = Programme::new(&programme_id, &name);
        ui::next_slide();
        if ui::yes_or_no("Are you sure you want to add this programme?", false) {
            self.programmes().add(new_programme);
            ui::message("Programme added successfully.");
        } else {
            ui::message("Programme addition cancelled.");
        }
    }

    fn remove_programme(&self) {
        if self.programmes().is_empty() {
            self.display_programme_list();
            return;
        }
        let mut in_use = Vec::new();
        for programme in self.programmes().iter() {
            let id = programme.borrow().programme_id.clone();
            if self.references.what_programme_has(&id).is_some() {
                in_use.push(id);
            }
        }
        let free = choices::without(choices::programmes(&self.programmes()), &in_use);
        if free.is_empty() {
            ui::message(
                "No programme can be removed: they all have students, registrants or tutorial groups.",
            );
            return;
        }
        self.display_programme_list();
        let question = Question::new("Enter Programme ID to remove", ": ", Kind::Id).with(free);
        let id_to_remove = upper(&question.ask());
        let mut programme_found = false;
        let mut index_to_remove = -1;
        let programmes = self.programmes();
        for i in 0..programmes.size() {
            if let Some(programme) = programmes.get(i) {
                if programme.borrow().programme_id == id_to_remove {
                    index_to_remove = i;
                    programme_found = true;
                    break;
                }
            }
        }
        if !programme_found {
            ui::message(&format!("Programme with ID '{id_to_remove}' not found.\n"));
            ui::next_slide();
            return;
        }
        if let Some(has) = self.references.what_programme_has(&id_to_remove) {
            ui::message(&format!(
                "Programme '{id_to_remove}' cannot be removed: it has {has}."
            ));
            return;
        }
        ui::next_slide();
        if ui::yes_or_no("Are you sure you want to remove this programme?", true) {
            let associations_to_remove: DList<R<ProgrammeCourseAssociation>> = DList::new();
            for association in self.associations().iter() {
                if association.borrow().programme_id == id_to_remove {
                    associations_to_remove.add(association);
                }
            }
            for association in associations_to_remove.iter() {
                let index = self.associations().position_of(&association);
                if index != -1 {
                    self.associations().remove(index);
                }
            }
            if let Some(programme) = programmes.get(index_to_remove) {
                self.references.clear_queue(&programme);
            }
            programmes.remove(index_to_remove);
            ui::message("Programme removed successfully.");
        } else {
            ui::message("Programme removal cancelled.");
        }
    }

    fn edit_programme_details(&self) {
        if self.programmes().is_empty() {
            self.display_programme_list();
            return;
        }
        self.display_programme_list();
        let old_programme_id = self.ask_programme("Enter Programme ID to edit");
        let mut programme_to_edit = None;
        for programme in self.programmes().iter() {
            if programme.borrow().programme_id == old_programme_id {
                programme_to_edit = Some(programme);
                break;
            }
        }
        let Some(programme_to_edit) = programme_to_edit else {
            ui::message(&format!(
                "Programme with ID '{old_programme_id}' not found."
            ));
            return;
        };
        let mut new_programme_id;
        let mut question = Question::new("Enter new Programme ID (Format: XXX)", "", Kind::Text)
            .current(&old_programme_id);
        question.console =
            format!("Enter new Programme ID (Format: XXX, Current: {old_programme_id}): ");
        loop {
            new_programme_id = upper(&question.ask());
            if !is_upper_letters(&new_programme_id, 3) {
                ui::message("Programme ID must be in the format of 3 letters without spaces.\n");
            } else if new_programme_id != old_programme_id
                && self.programme_id_exists(&new_programme_id)
            {
                ui::message(&format!(
                    "A programme with this ID '{new_programme_id}' already exists.\n"
                ));
            } else {
                break;
            }
        }
        let current = programme_to_edit.borrow().programme_name.clone();
        let question = Question::new(
            "Enter new Programme Name",
            &format!(" (Current: {current}): "),
            Kind::Text,
        )
        .current(&current);
        let new_programme_name = upper(&trim(&question.ask()));
        if new_programme_name.is_empty() {
            ui::message("Programme Name cannot be empty.\n");
            return;
        }
        ui::next_slide();
        if ui::yes_or_no(
            "Are you sure you want to update the programme details?",
            false,
        ) {
            {
                let mut p = programme_to_edit.borrow_mut();
                p.programme_id = new_programme_id.clone();
                p.programme_name = new_programme_name;
            }
            for association in self.associations().iter() {
                let matches = association.borrow().programme_id == old_programme_id;
                if matches {
                    association.borrow_mut().programme_id = new_programme_id.clone();
                }
            }
            self.references
                .rename_programme(&old_programme_id, &new_programme_id);
            ui::message("Programme details updated successfully.");
        } else {
            ui::message("Programme details update cancelled.");
        }
    }

    fn add_course_to_programme(&self) {
        let course_list = self.faculty.borrow().course_list.clone();
        if course_list.is_empty() {
            ui::next_slide();
            ui::message("Course List is Empty.");
            ui::exit();
            return;
        }
        self.display_programme_list();
        let programme_id = self.ask_programme("Enter Programme ID to add course");
        let mut selected_programme = None;
        for programme in self.programmes().iter() {
            if programme.borrow().programme_id == programme_id {
                selected_programme = Some(programme);
                break;
            }
        }
        if selected_programme.is_none() {
            ui::message(&format!("Programme with ID '{programme_id}' not found.\n"));
            return;
        }
        ui::next_slide();
        ui::title("List of Courses");
        println("Course Code          Course Type     ");
        println("-----------------------------------------------");
        for course in course_list.iter() {
            let c = course.borrow();
            println(&format!("{}              {}", c.course_code, c.course_type));
        }
        ui::next_slide();
        loop {
            let mut added = Vec::new();
            for association in self.associations().iter() {
                let a = association.borrow();
                if a.programme_id == programme_id {
                    added.push(a.course_code.clone());
                }
            }
            let question = Question::new(
                "Enter course code to add",
                " (or 'done' to finish): ",
                Kind::Id,
            )
            .or("done", "Finish")
            .with(choices::without(choices::courses(&course_list), &added));
            let course_code = upper(&question.ask());
            if eq_ignore_case("DONE", &course_code) {
                break;
            }
            let mut selected_course = None;
            for course in course_list.iter() {
                if course.borrow().course_code == course_code {
                    selected_course = Some(course);
                    break;
                }
            }
            let Some(selected_course) = selected_course else {
                ui::message(&format!("Course with code '{course_code}' not found.\n"));
                continue;
            };
            let mut course_already_added = false;
            for association in self.associations().iter() {
                let a = association.borrow();
                if a.programme_id == programme_id && a.course_code == course_code {
                    ui::message(&format!(
                        "Course with Code '{course_code}' is already existed in the Programme.\n"
                    ));
                    course_already_added = true;
                    break;
                }
            }
            if course_already_added {
                continue;
            }
            let course_type = selected_course.borrow().course_type.clone();
            let association =
                ProgrammeCourseAssociation::new(&programme_id, &course_code, &course_type);
            self.associations().add(association);
            ui::message(&format!(
                "Course '{course_code}' added to programme successfully.\n"
            ));
        }
        ui::next_slide();
        ui::exit();
    }

    fn ask_programme(&self, text: &str) -> String {
        let question =
            Question::new(text, ": ", Kind::Id).with(choices::programmes(&self.programmes()));
        upper(&question.ask())
    }

    fn programme_id_exists(&self, programme_id: &str) -> bool {
        self.faculty_list.iter().any(|f| {
            f.borrow()
                .programme_list
                .iter()
                .any(|p| p.borrow().programme_id == programme_id)
        })
    }

    fn remove_course_from_programme(&self) {
        if self.programmes().is_empty() {
            ui::message("Programme List is Empty.");
            ui::exit();
            return;
        }
        self.display_programme_list();
        let programme_id = self.ask_programme("Enter Programme ID to remove course");
        let mut selected_programme = None;
        for programme in self.programmes().iter() {
            if programme.borrow().programme_id == programme_id {
                selected_programme = Some(programme);
                break;
            }
        }
        let Some(selected_programme) = selected_programme else {
            ui::message(&format!("Programme with ID '{programme_id}' not found.\n"));
            return;
        };
        let mut has_courses = false;
        for association in self.associations().iter() {
            if association.borrow().programme_id == programme_id {
                has_courses = true;
                break;
            }
        }
        if !has_courses {
            ui::message(&format!(
                "Programme with ID '{programme_id}' has no courses added.\n"
            ));
            return;
        }
        ui::title(&format!(
            "Programme - {}",
            selected_programme.borrow().programme_name
        ));
        println("Course Code          Course Type");
        println("-----------------------------------------------");
        let codes = DList::new();
        for association in self.associations().iter() {
            let a = association.borrow();
            if a.programme_id == programme_id {
                println(&format!("{}             {}", a.course_code, a.course_type));
                codes.add(a.course_code.clone());
            }
        }
        ui::next_slide();
        let courses = self.faculty.borrow().course_list.clone();
        let question = Question::new("Enter Course Code to remove", ": ", Kind::Id)
            .with(choices::courses_with(&codes, &courses));
        let course_code = upper(&question.ask());
        let mut association_to_remove = None;
        for association in self.associations().iter() {
            let hit = {
                let a = association.borrow();
                a.programme_id == programme_id && a.course_code == course_code
            };
            if hit {
                association_to_remove = Some(association);
                break;
            }
        }
        let Some(association_to_remove) = association_to_remove else {
            ui::message(&format!(
                "Course with code '{course_code}' not found in programme with ID '{programme_id}'.\n"
            ));
            return;
        };
        let groups = self
            .references
            .groups_with_course(&programme_id, &course_code);
        ui::next_slide();
        if !groups.is_empty() {
            ui::message(&format!(
                "{} tutorial group(s) of the programme will lose this course too.",
                groups.size()
            ));
        }
        if ui::yes_or_no(
            "Are you sure you want to remove this course from the programme?",
            true,
        ) {
            let associations = self.associations();
            let mut index_to_remove = -1;
            for i in 0..associations.size() {
                if let Some(association) = associations.get(i) {
                    if std::rc::Rc::ptr_eq(&association, &association_to_remove) {
                        index_to_remove = i;
                        break;
                    }
                }
            }
            if index_to_remove == -1 {
                ui::message(&format!(
                    "Course with code '{course_code}' not found in programme with ID '{programme_id}'.\n"
                ));
                return;
            }
            associations.remove(index_to_remove);
            self.references.remove_from_groups(&groups);
            ui::message("Course removed successfully from the programme.");
        } else {
            ui::message("Course removal cancelled.");
        }
    }

    fn display_programme_list(&self) {
        if self.programmes().is_empty() {
            ui::next_slide();
            ui::note("No programmes added.");
            ui::exit();
        } else {
            ui::next_slide();
            ui::title("List of Programmes");
            println("Programme ID          Programme Name");
            println("-----------------------------------------------");
            for programme in self.programmes().iter() {
                let p = programme.borrow();
                println(&format!(
                    "{}                   {}",
                    p.programme_id, p.programme_name
                ));
            }
        }
    }

    fn display_programme_course_list(&self) {
        if self.associations().is_empty() {
            ui::next_slide();
            ui::note("No programme has been added any course(s).");
            ui::exit();
            return;
        }
        ui::next_slide();
        ui::title("Programme Course List");
        println("Programme ID        Course ID          Course Type");
        println("------------------------------------------------------------");
        for association in self.associations().iter() {
            let a = association.borrow();
            println(&format!(
                "{}                 {}           {}",
                a.programme_id, a.course_code, a.course_type
            ));
        }
    }

    fn programme_course_summary_report(&self) {
        ui::next_slide();
        ui::title("Programme-Course Association Summary Report");
        println("--  List of programmes Details  --");
        println("\n------------------------------------------------------------\n");
        println(&format!(
            "Total number of programmes: {}",
            self.programmes().size()
        ));
        for programme in self.programmes().iter() {
            let mut num_courses: i32 = 0;
            let p = programme.borrow();
            println(&format!(
                "Programme ID   : {}\nProgramme Name : {}",
                p.programme_id, p.programme_name
            ));
            for association in self.associations().iter() {
                if association.borrow().programme_id == p.programme_id {
                    num_courses = num_courses.wrapping_add(1);
                }
            }
            println(&format!(
                "Number of courses associated with this programme: {num_courses}"
            ));
            println("\n------------------------------------------------------------\n");
        }
        ui::title("List of associations with programme Details");
        println("------------------------------------------------------------");
        println(&format!(
            "    Total number of associations: {}                       ",
            self.associations().size()
        ));
        println("------------------------------------------------------------");
        println("    Programme ID    |    Course Code    |    Course Type    ");
        println("--------------------|-------------------|-------------------");
        for association in self.associations().iter() {
            let a = association.borrow();
            println(&format!(
                "    {}             |    {}       |    {}",
                a.programme_id, a.course_code, a.course_type
            ));
            println("--------------------|-------------------|-------------------");
        }
        ui::next_slide();
        ui::press_to_cont();
    }
}

// ========================================================== CourseManagement

thread_local! {
    /// `CourseManagement.ui`, one instance for the whole class.
    static COURSE_MENUS: (Menu, Menu) = (
        Menu::of(
            "Course Management Option List",
            &[
                "Add New Course",
                "Remove Course",
                "Edit Course Details",
                "Course Material",
                "View Course List Details",
                "View Course Taken By Each Programme",
                "Exit",
            ],
        ),
        Menu::of(
            "Course Material Option",
            &[
                "Add course material to course",
                "Remove course material from course",
                "View course's course material",
                "Course Material Summary Report",
                "Exit",
            ],
        ),
    );
}

const MATERIAL_OPTIONS: [&str; 6] = [
    "Lecture Notes",
    "Lecture Slides",
    "Tutorial Slides",
    "Tutorial Questions",
    "Practical Notes",
    "Practical Questions",
];

fn is_course_type(s: &str) -> bool {
    s == "MAIN" || s == "ELECTIVE" || s == "REPEAT"
}

/// A question for a value to put in the place of `current`.
fn change_question(text: &str, current: &str, kind: Kind) -> Question {
    Question::new(text, &format!(" (current: {current}): "), kind).current(current)
}

fn course_type_question(text: &str, end: &str) -> Question {
    Question::new(text, end, Kind::Value)
        .or("Main", "Main")
        .or("Elective", "Elective")
        .or("Repeat", "Repeat")
}

struct CourseManagement {
    faculty: R<Faculty>,
    course_list: DList<R<Course>>,
    course_material_list: DList<String>,
    references: Rc<CodeReferences>,
}

impl CourseManagement {
    fn new(faculty: R<Faculty>, references: Rc<CodeReferences>) -> Self {
        let (course_list, course_material_list) = {
            let f = faculty.borrow();
            (f.course_list.clone(), f.course_material_list.clone())
        };
        Self {
            faculty,
            course_list,
            course_material_list,
            references,
        }
    }

    fn associations(&self) -> DList<R<ProgrammeCourseAssociation>> {
        self.faculty.borrow().programme_course_list.clone()
    }

    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match COURSE_MENUS.with(|m| m.0.display_and_get_choice()) {
                1 => self.add_course(),
                2 => self.remove_course(),
                3 => self.course_edit(),
                4 => self.course_material(),
                5 => self.display_course_list_details(),
                6 => self.display_course_taken_by_programme(),
                7 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn has_course(&self, course_code: &str) -> bool {
        let mut courses = self.course_list.iter();
        courses.any(|c| c.borrow().course_code == course_code)
    }

    fn add_course(&self) {
        let mut course_code;
        loop {
            ui::next_slide();
            course_code = upper(&ui::ask(
                "Enter Course Code (Format: XXXX1234)",
                ": \n",
                Kind::Text,
            ));
            if is_course_code(&course_code) {
                break;
            }
            ui::message(
                "Course Code must be in the format of 4 letters with 4 digits without spaces.",
            );
        }
        if self.has_course(&course_code) {
            ui::message(&format!("Course Code '{course_code}' already exists."));
            return;
        }
        if self
            .references
            .is_course_elsewhere(&self.faculty, &course_code)
        {
            ui::message(&format!(
                "Course Code '{course_code}' already exists in another faculty."
            ));
            return;
        }
        let mut course_name;
        loop {
            course_name = upper(&trim(&ui::ask("Enter Course Name", ": \n", Kind::Text)));
            if !course_name.is_empty() {
                break;
            }
            ui::message("Course Name cannot be empty.");
        }
        let mut course_type;
        loop {
            course_type = upper(
                &course_type_question("Enter Course Type", " (Main, Elective, Repeat): \n").ask(),
            );
            if is_course_type(&course_type) {
                break;
            }
            ui::message("Course Type must be either 'Main' or 'Elective'or 'Repeat'.");
        }
        let price = loop {
            if let Some(v) = parse_price(&ui::ask("Enter Price(RM)", ": \n", Kind::Number)) {
                break v;
            }
            ui::message(PRICE_LIMITS);
        };
        let credit_hour = loop {
            let input = ui::ask("Enter Credit Hour(s)", ": \n", Kind::Number);
            if let Some(v) = parse_credit_hour(&input) {
                break v;
            }
            ui::message("Credit Hours must be a whole number, 1 or more.");
        };
        let new_course = Course::new(&course_code, &course_name, &course_type, price, credit_hour);
        ui::next_slide();
        if ui::yes_or_no("Are you sure you want to save this course?", false) {
            self.course_list.add(new_course);
            ui::message("Course added to list.");
        } else {
            ui::message("Course not saved.");
        }
    }

    fn remove_course(&self) {
        if self.course_list.is_empty() {
            self.display_course_list();
            return;
        }
        let mut in_use = Vec::new();
        for course in self.course_list.iter() {
            let code = course.borrow().course_code.clone();
            if self.references.count_students(&self.faculty, &code) > 0 {
                in_use.push(code);
            }
        }
        let free = choices::without(choices::courses(&self.course_list), &in_use);
        if free.is_empty() {
            ui::message("No course can be removed: they all have students.");
            return;
        }
        ui::next_slide();
        self.display_course_list();
        let question = Question::new("Enter the Course Code to remove", ":\n", Kind::Id).with(free);
        let course_id_to_remove = upper(&question.ask());
        let mut course_index_to_remove = -1;
        for i in 0..self.course_list.size() {
            if let Some(course) = self.course_list.get(i) {
                if course.borrow().course_code == course_id_to_remove {
                    course_index_to_remove = i;
                    break;
                }
            }
        }
        if course_index_to_remove == -1 {
            not_found(&format!(
                "Course with Code {course_id_to_remove} not found!"
            ));
            return;
        }
        let students = self
            .references
            .count_students(&self.faculty, &course_id_to_remove);
        if students > 0 {
            ui::message(&format!(
                "Course '{course_id_to_remove}' cannot be removed: it has {students} student(s)."
            ));
            return;
        }
        let Some(course_to_remove) = self.course_list.get(course_index_to_remove) else {
            return;
        };
        let assignments = self
            .references
            .count_assignments(&self.faculty, &course_id_to_remove);
        ui::next_slide();
        if assignments > 0 {
            ui::message(&format!(
                "Its {assignments} assignment(s) to tutors and tutorial groups will go too."
            ));
        }
        let sure = {
            let c = course_to_remove.borrow();
            format!(
                "Are you sure you want to remove the course {} - {}?",
                c.course_code, c.course_name
            )
        };
        if ui::yes_or_no(&sure, true) {
            self.course_list.remove(course_index_to_remove);
            let associations = self.associations();
            let mut i: i32 = 0;
            while i < associations.size() {
                if let Some(association) = associations.get(i) {
                    if association.borrow().course_code == course_id_to_remove {
                        associations.remove(i);
                        i -= 1;
                    }
                }
                i += 1;
            }
            let prefix = format!("{course_id_to_remove}:");
            let mut i: i32 = 0;
            while i < self.course_material_list.size() {
                if let Some(material) = self.course_material_list.get(i) {
                    if material.starts_with(&prefix) {
                        self.course_material_list.remove(i);
                        i -= 1;
                    }
                }
                i += 1;
            }
            if assignments > 0 {
                self.references
                    .remove_assignments(&self.faculty, &course_id_to_remove);
            }
            ui::message("Course removed successfully.");
        } else {
            ui::message("Removal cancelled.");
        }
    }

    fn course_edit(&self) {
        if self.course_list.is_empty() {
            self.display_course_list();
            return;
        }
        self.display_course_list();
        let course_code_to_edit =
            self.ask_course("Enter the Course Code of the course to edit", ": ");
        let mut course_to_edit = None;
        for i in 0..self.course_list.size() {
            if let Some(course) = self.course_list.get(i) {
                if course.borrow().course_code == course_code_to_edit {
                    course_to_edit = Some(course);
                    break;
                }
            }
        }
        let Some(course_to_edit) = course_to_edit else {
            not_found(&format!(
                "Course Code with {course_code_to_edit} not found!"
            ));
            return;
        };
        {
            let c = course_to_edit.borrow();
            println(&format!(
                "Editing course: {} - {}",
                c.course_code, c.course_name
            ));
        }
        let mut new_course_code;
        let question = change_question("Enter new course code", &course_code_to_edit, Kind::Text);
        loop {
            new_course_code = upper(&trim(&question.ask()));
            if !is_course_code(&new_course_code) {
                ui::message(
                    "Course Code must be in the format of 4 letters followed by 4 digits without spaces. \n",
                );
            } else if new_course_code == course_code_to_edit {
                break;
            } else if self.has_course(&new_course_code) {
                ui::message(&format!("Course ID '{new_course_code}' already exists."));
            } else if self
                .references
                .is_course_elsewhere(&self.faculty, &new_course_code)
            {
                ui::message(&format!(
                    "Course ID '{new_course_code}' already exists in another faculty."
                ));
            } else {
                break;
            }
        }
        let mut new_course_name;
        let current = course_to_edit.borrow().course_name.clone();
        let question = change_question("Enter new course name", &current, Kind::Text);
        loop {
            new_course_name = upper(&trim(&question.ask()));
            if !new_course_name.is_empty() {
                break;
            }
            ui::message("Course Name cannot be empty.\n");
        }
        let mut new_course_type;
        let current = course_to_edit.borrow().course_type.clone();
        let question =
            course_type_question("Enter new course type", &format!(" (current: {current}): "))
                .current(&current);
        loop {
            new_course_type = upper(&question.ask());
            if is_course_type(&new_course_type) {
                break;
            }
            ui::message("Course Type must be either 'Main' or 'Elective' or 'Repeat'.\n");
        }
        let current = double_to_string(course_to_edit.borrow().price);
        let question = change_question("Enter new fee", &current, Kind::Number);
        let new_price = loop {
            if let Some(v) = parse_price(&question.ask()) {
                break v;
            }
            ui::message(&format!("{PRICE_LIMITS}\n"));
        };
        let current = course_to_edit.borrow().credit_hour.to_string();
        let question = change_question("Enter new credit hour", &current, Kind::Number);
        let new_credit_hour = loop {
            if let Some(v) = parse_credit_hour(&question.ask()) {
                break v;
            }
            ui::message("Credit Hours must be a whole number, 1 or more.\n");
        };
        ui::next_slide();
        if ui::yes_or_no("Are you sure you want to save changes?", false) {
            {
                let mut c = course_to_edit.borrow_mut();
                c.course_code = new_course_code.clone();
                c.course_name = new_course_name;
                c.course_type = new_course_type.clone();
                c.price = new_price;
                c.credit_hour = new_credit_hour;
            }
            for association in self.associations().iter() {
                let hit = association.borrow().course_code == course_code_to_edit;
                if hit {
                    let mut a = association.borrow_mut();
                    a.course_code = new_course_code.clone();
                    a.course_type = new_course_type.clone();
                }
            }
            let prefix = format!("{course_code_to_edit}:");
            for i in 0..self.course_material_list.size() {
                if let Some(material) = self.course_material_list.get(i) {
                    if material.starts_with(&prefix) {
                        let rest = &material[course_code_to_edit.len()..];
                        self.course_material_list
                            .set(i, format!("{new_course_code}{rest}"));
                    }
                }
            }
            let staying = self.references.rename_course(
                &self.faculty,
                &course_code_to_edit,
                &new_course_code,
            );
            ui::message("Course details updated successfully.");
            if staying > 0 {
                ui::message(&format!(
                    "{staying} tutor(s) stay with the other faculty's course '{course_code_to_edit}'."
                ));
            }
        } else {
            ui::message("Changes discarded.");
        }
    }

    fn course_material(&self) {
        let mut exit = false;
        while !exit {
            match COURSE_MENUS.with(|m| m.1.display_and_get_choice()) {
                1 => self.add_course_material(),
                2 => self.remove_course_material(),
                3 => self.display_course_list_material(),
                4 => self.course_material_summary_report(),
                5 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn add_course_material(&self) {
        if self.course_list.is_empty() {
            self.display_course_list();
            return;
        }
        self.display_course_list();
        let course_id = self.ask_course("Enter the Course Code to add materials", ":\n");
        let mut selected_course = None;
        for course in self.course_list.iter() {
            if course.borrow().course_code == course_id {
                selected_course = Some(course);
                break;
            }
        }
        let Some(selected_course) = selected_course else {
            ui::message("Course not found.");
            return;
        };
        ui::next_slide();
        println("Choose materials to add ('done' to finish):");
        for (i, option) in MATERIAL_OPTIONS.iter().enumerate() {
            println(&format!("{}. {option}", i + 1));
        }
        let code = selected_course.borrow().course_code.clone();
        loop {
            let mut question =
                Question::new("Enter the number of the material to add", ":\n", Kind::Id)
                    .or("done", "Finish");
            for (i, option) in MATERIAL_OPTIONS.iter().enumerate() {
                if !self
                    .course_material_list
                    .contains(&format!("{code}:{option}"))
                {
                    question = question.or(&(i + 1).to_string(), option);
                }
            }
            let input = upper(&question.ask());
            if eq_ignore_case("DONE", &input) {
                break;
            }
            let Ok(material_index) = parse_int(&input) else {
                ui::message("Invalid input. Please enter a number or 'done' to finish.\n");
                continue;
            };
            let Some(index) = usize::try_from(material_index)
                .ok()
                .filter(|&n| (1..=MATERIAL_OPTIONS.len()).contains(&n))
            else {
                ui::message("Invalid input. Please enter a valid number.\n");
                continue;
            };
            let material = MATERIAL_OPTIONS[index - 1];
            let entry = format!("{code}:{material}");
            if self.course_material_list.contains(&entry) {
                ui::message(&format!(
                    "Material '{material}' has already been added to the course.\n"
                ));
                continue;
            }
            self.course_material_list.add(entry);
            ui::message(&format!(
                "Material '{material}' added to course '{code}'.\n"
            ));
            ui::next_slide();
        }
        ui::message("Materials added successfully.");
    }

    fn remove_course_material(&self) {
        if self.course_material_list.is_empty() {
            ui::next_slide();
            ui::message("No material added to any course yet.");
            ui::exit();
            return;
        }
        self.display_course_list();
        let course_id = self.ask_course("Enter the Course ID to remove materials from", ":\n");
        let mut question = Question::new(
            "Enter the number of the material to remove",
            " (or type 'cancel' to exit):\n",
            Kind::Id,
        )
        .or("cancel", "Remove nothing");
        let mut found = false;
        let to_remove_indices: DList<i32> = DList::new();
        let prefix = format!("{course_id}:");
        for i in 0..self.course_material_list.size() {
            if let Some(material) = self.course_material_list.get(i) {
                if material.starts_with(&prefix) {
                    to_remove_indices.add(i);
                    let number = to_remove_indices.size().to_string();
                    println(&format!("{number}. {}", after_colon(&material)));
                    question = question.or(&number, &after_colon(&material));
                    found = true;
                }
            }
        }
        if !found {
            ui::message("No materials found for the given course ID.\n");
            return;
        }
        let input = upper(&question.ask());
        if eq_ignore_case("CANCEL", &input) {
            ui::message("Removal cancelled.");
            return;
        }
        let Ok(material_index) = parse_int(&input) else {
            ui::message("Invalid input. Please enter a number or 'cancel' to exit.\n");
            return;
        };
        if material_index < 1 || material_index > to_remove_indices.size() {
            ui::message("Invalid input. Please enter a valid number.\n");
            return;
        }
        let Some(material_to_remove_index) = to_remove_indices.get(material_index - 1) else {
            return;
        };
        self.course_material_list.remove(material_to_remove_index);
        ui::message("Material removed successfully.");
    }

    fn display_course_list_material(&self) {
        if self.course_material_list.is_empty() {
            ui::next_slide();
            ui::message("No material added to any course yet.");
            ui::exit();
            return;
        }
        ui::next_slide();
        ui::title("Course List with Materials");
        for course in self.course_list.iter() {
            let c = course.borrow();
            println(&format!("Course ID        : {}", c.course_code));
            println(&format!("Course Name      : {}", c.course_name));
            println("Course Materials");
            let mut materials_found = false;
            let prefix = format!("{}:", c.course_code);
            for material in self.course_material_list.iter() {
                if material.starts_with(&prefix) {
                    println(&format!("- {}", after_colon(&material)));
                    materials_found = true;
                }
            }
            if !materials_found {
                println("- No materials found for this course ");
            }
            println("-------------------------------------------------\n");
        }
    }

    fn display_course_list_details(&self) {
        if self.course_list.is_empty() {
            ui::next_slide();
            ui::message("No courses added.");
            ui::exit();
            return;
        }
        ui::title("Current semester available courses");
        for course in self.course_list.iter() {
            let c = course.borrow();
            println(&format!(
                "Course Code  : {}\nName         : {}\nCourse Type  : {}\nCourse Fee   : RM{}\nCredit Hours : {}\n",
                c.course_code,
                c.course_name,
                c.course_type,
                double_to_string(c.price),
                c.credit_hour
            ));
        }
        ui::press_to_cont();
    }

    fn display_course_taken_by_programme(&self) {
        let (programmes, faculty_name) = {
            let f = self.faculty.borrow();
            (f.programme_list.clone(), f.faculty_name.clone())
        };
        if programmes.is_empty() {
            ui::next_slide();
            ui::note("No programmes available.");
            ui::exit();
            return;
        }
        let associations = self.associations();
        if associations.is_empty() {
            ui::next_slide();
            ui::note("Programme hasn't added any course.");
            ui::exit();
            return;
        }
        println("------------------------------------------------------------------");
        println(&format!("Faculty: {faculty_name}"));
        println("------------------------------------------------------------------");
        for programme in programmes.iter() {
            let p = programme.borrow();
            println(&format!(
                "Programme ID   : {}\nProgramme Name : {}",
                p.programme_id, p.programme_name
            ));
            let mut programme_has_courses = false;
            for association in associations.iter() {
                let a = association.borrow();
                if a.programme_id == p.programme_id {
                    let course_code = &a.course_code;
                    let mut course_found = false;
                    for course in self.course_list.iter() {
                        let c = course.borrow();
                        if &c.course_code == course_code {
                            if !programme_has_courses {
                                println(" == Courses for this Programme == ");
                                programme_has_courses = true;
                            }
                            println("");
                            println(&format!(
                                "    - Course Code : {}\n    - Name        : {}\n    - Course Type : {}",
                                c.course_code, c.course_name, a.course_type
                            ));
                            course_found = true;
                            break;
                        }
                    }
                    if !course_found {
                        println(&format!("    - Course with code {course_code} not found."));
                    }
                }
            }
            if !programme_has_courses {
                println("  No courses found for this programme.");
            }
            ui::next_slide();
        }
        ui::press_to_cont();
    }

    fn ask_course(&self, text: &str, end: &str) -> String {
        let question = Question::new(text, end, Kind::Id).with(choices::courses(&self.course_list));
        upper(&question.ask())
    }

    fn display_course_list(&self) {
        if self.course_list.is_empty() {
            ui::next_slide();
            ui::message("No courses added.");
            ui::exit();
            return;
        }
        ui::next_slide();
        ui::title("Course List");
        println("Course Code         Course Name");
        println("--------------------------------------------------------");
        for course in self.course_list.iter() {
            let c = course.borrow();
            println(&format!("{}            {}", c.course_code, c.course_name));
        }
        ui::next_slide();
    }

    fn count_material(&self, material: &str) -> i32 {
        let suffix = format!(":{material}");
        let mut count = 0;
        for entry in self.course_material_list.iter() {
            if entry.ends_with(&suffix) {
                count += 1;
            }
        }
        count
    }

    fn course_material_summary_report(&self) {
        ui::next_slide();
        ui::title("Course Material Summary Report");
        let total_materials = self.course_material_list.size();
        println(&format!(
            "Total number of course materials assigned: {total_materials}"
        ));
        println("-------------------------------------------------");
        ui::title("Course Material Details");
        println(&format!(
            "- Lecture Notes       : {}",
            self.count_material("Lecture Notes")
        ));
        println(&format!(
            "- Lecture Slides      : {}",
            self.count_material("Lecture Slides")
        ));
        println(&format!(
            "- Tutorial Slides     : {}",
            self.count_material("Tutorial Slides")
        ));
        println(&format!(
            "- Tutorial Questions  : {}",
            self.count_material("Tutorial Questions")
        ));
        println(&format!(
            "- Practical Notes     : {}",
            self.count_material("Practical Notes")
        ));
        println(&format!(
            "- Practical Questions : {}",
            self.count_material("Practical Questions")
        ));
        println("\n");
        let total_courses = self.course_list.size();
        let mut courses_with_materials: i32 = 0;
        if self.course_material_list.is_empty() {
            ui::message("No course materials added.");
        } else {
            for course in self.course_list.iter() {
                if !self.materials_of(&course).is_empty() {
                    courses_with_materials += 1;
                }
            }
        }
        if self.course_material_list.is_empty() {
            return;
        }
        ui::title("Course's Course Material Details");
        for course in self.course_list.iter() {
            {
                let c = course.borrow();
                println(&format!("Course ID: {}", c.course_code));
                println(&format!("Course Name: {}", c.course_name));
            }
            println("Materials:");
            let course_materials = self.materials_of(&course);
            if course_materials.is_empty() {
                println("- No materials have been added to this course yet!");
            } else {
                for material in course_materials {
                    println(&format!("- {material}"));
                }
            }
            println("-------------------------------------------------\n");
        }
        println(&format!(
            "\nCourses registered with materials: {courses_with_materials}/{total_courses}"
        ));
        ui::next_slide();
        ui::press_to_cont();
    }

    /// The materials stored under the course's code.
    fn materials_of(&self, course: &R<Course>) -> Vec<String> {
        let prefix = format!("{}:", course.borrow().course_code);
        self.course_material_list
            .iter()
            .filter(|m| m.starts_with(&prefix))
            .map(|m| after_colon(&m))
            .collect()
    }
}
