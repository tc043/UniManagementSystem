//! Tutorial Group Management Subsystem: the original
//! `TutorialGroupManagementSubsystem`, `TutorialGroupAdministration`,
//! `TutorialGroupStudentManagement`, `TutorialGroupManagementReport` and
//! their boundary classes.

use crate::choices;
use crate::entity::{
    combine, ids_of, Programme, Student, TutorTutorialGrpAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::num::parse_int;
use crate::java::text::{is_ascii_digits, left, right, trim, upper};
use crate::java::{print, println, DList, JObj};
use crate::ui::{self, Choice, Kind, Menu, Question};
use crate::university::University;
use std::rc::Rc;

// ============================================================ shared prompts

/// `getProgramme(programmeList)`: the last programme with the ID wins.
fn get_programme(programme_list: &DList<R<Programme>>) -> Option<R<Programme>> {
    let mut s = None;
    let question = Question::new("Enter Programme ID", " (eg. RDS) : ", Kind::Id)
        .with(choices::programmes(programme_list));
    let programme_id = upper(&trim(&question.ask()));
    if !programme_list.is_empty() {
        for e in programme_list.iter() {
            if e.borrow().programme_id == programme_id {
                s = Some(e);
            }
        }
    }
    s
}

/// `getTutorialGroup(programmeId, tutorialGroupList)`: the last group with
/// the ID wins; the programme ID is unused.
fn get_tutorial_group(group_list: &DList<R<TutorialGroup>>) -> Option<R<TutorialGroup>> {
    find_group(group_list, choices::groups(group_list))
}

/// The same, where `group` is of no use.
fn get_other_group(
    group_list: &DList<R<TutorialGroup>>,
    group: &R<TutorialGroup>,
) -> Option<R<TutorialGroup>> {
    let groups = choices::groups(group_list);
    find_group(group_list, choices::without(groups, &[group_id(group)]))
}

fn find_group(
    group_list: &DList<R<TutorialGroup>>,
    offered: Vec<Choice>,
) -> Option<R<TutorialGroup>> {
    let mut s = None;
    let question = Question::new("Enter Group ID", " (eg. G0001) : ", Kind::Id).with(offered);
    let group_id = upper(&trim(&question.ask()));
    if !group_list.is_empty() {
        for e in group_list.iter() {
            if e.borrow().group_id == group_id {
                s = Some(e);
            }
        }
    }
    s
}

/// `getStudent(studentList)`: the last student with the ID wins.
fn get_student(student_list: &DList<R<Student>>) -> Option<R<Student>> {
    find_student(student_list, choices::students(student_list))
}

/// The same, where only the students in `offered` are of use.
fn find_student(student_list: &DList<R<Student>>, offered: Vec<Choice>) -> Option<R<Student>> {
    let mut s = None;
    let question = Question::new("Enter Student ID", " (eg. S000001): ", Kind::Id).with(offered);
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

/// `showStudentList`; the administration UI starts with a blank line.
fn show_student_list(student_list: &DList<R<Student>>, leading_newline: bool) {
    if leading_newline {
        println("\nStudent List : ");
    } else {
        println("Student List : ");
    }
    let rule = "=".repeat(73);
    println(&rule);
    println(&format!(
        "| {} | {} | {} | {} |",
        left("Student Name", 20),
        left("Student ID", 10),
        left("Programme", 10),
        left("Registered at", 20)
    ));
    println(&rule);
    print(&student_list.to_jstring());
    println(&rule);
}

/// `parseCount`: digits only, else 0; a number too big for an `int` is 0.
fn read_count(question: &Question) -> i32 {
    let input = question.ask();
    if is_ascii_digits(&input) {
        parse_int(&input).unwrap_or(0)
    } else {
        0
    }
}

/// `isCapacity(capacity)`: says so if a group can't have this capacity.
fn is_capacity(capacity: i32) -> bool {
    if (1..=MAX_CAPACITY).contains(&capacity) {
        return true;
    }
    ui::message(&format!("Capacity must be from 1 to {MAX_CAPACITY}."));
    false
}

/// Whether `student` is the group's representative (`Student.equals`).
pub fn is_rep(group: &R<TutorialGroup>, student: &R<Student>) -> bool {
    group
        .borrow()
        .group_rep
        .as_ref()
        .is_some_and(|rep| student.jeq(rep))
}

const MAX_GROUPS_TO_ADD: i32 = 100;
const MAX_CAPACITY: i32 = 1000;

fn student_name(student: &R<Student>) -> String {
    student.borrow().reg.name.clone()
}

fn student_details(student: &R<Student>) -> String {
    student.borrow().details()
}

fn group_id(group: &R<TutorialGroup>) -> String {
    group.borrow().group_id.clone()
}

fn enrolled(group: &R<TutorialGroup>) -> DList<R<Student>> {
    group.borrow().enrolled_students.clone()
}

fn groups_of(programme: &R<Programme>) -> DList<R<TutorialGroup>> {
    programme.borrow().tutorial_group_list.clone()
}

fn programme_id(programme: &R<Programme>) -> String {
    programme.borrow().programme_id.clone()
}

// ======================================== TutorialGroupManagementSubsystem

pub struct TutorialGroupManagementSubsystem {
    menu: Menu,
    administration: TutorialGroupAdministration,
    student_management: TutorialGroupStudentManagement,
    report: TutorialGroupManagementReport,
}

impl TutorialGroupManagementSubsystem {
    pub fn new(data: University) -> Self {
        Self {
            menu: Menu::of(
                "Tutorial Group Management",
                &[
                    "Tutorial Group Management",
                    "Tutorial Group Student Management",
                    "Report",
                    "Exit",
                ],
            ),
            administration: TutorialGroupAdministration::new(data.clone()),
            student_management: TutorialGroupStudentManagement {
                menu: Menu::of(
                    "Tutorial Group Student Management",
                    &[
                        "Add Student to Tutorial Group",
                        "Remove Student from Tutorial Group",
                        "Change Tutorial Group for Student",
                        "List All Students in Tutorial Group",
                        "Search Student in Tutorial Group",
                        "Manage Waiting List Queue",
                        "Exit",
                    ],
                ),
                sub_menu: Menu::of(
                    "Waiting List Queue Management",
                    &[
                        "Add Students to Waiting List Queue",
                        "View Waiting List Queue",
                        "Exit",
                    ],
                ),
                student_list: data.student_list,
                programme_list: data.programme_list.clone(),
                waiting_list_history: data.waiting_list_history,
            },
            report: TutorialGroupManagementReport {
                menu: Menu::of(
                    "Tutorial Group Management Reports",
                    &[
                        "Generate Tutorial Group Summary Report",
                        "Generate Student Waiting List Report",
                        "Exit",
                    ],
                ),
                tutorial_group_list: data.tutorial_group_list,
                programme_list: data.programme_list,
            },
        }
    }

    pub fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.administration.run(),
                2 => self.student_management.run(),
                3 => self.report.run(),
                4 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }
}

// ============================================= TutorialGroupAdministration

struct TutorialGroupAdministration {
    menu: Menu,
    sub_menu1: Menu,
    sub_menu2: Menu,
    tutorial_group_list: DList<R<TutorialGroup>>,
    programme_list: DList<R<Programme>>,
    waiting_list_history: DList<R<Student>>,
    tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
    tutorial_grps_tutor_list: DList<R<TutorTutorialGrpAssociation>>,
}

impl TutorialGroupAdministration {
    fn new(data: University) -> Self {
        Self {
            menu: Menu::of(
                "Tutorial Group Management | Tutorial Group Administration",
                &[
                    "Creation And Modification",
                    "Assign Representative",
                    "Group Information",
                    "Exit",
                ],
            ),
            sub_menu1: Menu::of(
                "Tutorial Group Management | Tutorial Group Administration | Creation And Modification",
                &[
                    "Add New Tutorial Group",
                    "Remove Tutorial Group",
                    "Merge Tutorial Groups",
                    "Set Group Capacity",
                    "Exit",
                ],
            ),
            sub_menu2: Menu::of(
                "Tutorial Group Management | Tutorial Group Administration | Representative",
                &[
                    "Add Representative",
                    "Change Representative",
                    "Remove Representative",
                    "Exit",
                ],
            ),
            tutorial_group_list: data.tutorial_group_list,
            programme_list: data.programme_list,
            waiting_list_history: data.waiting_list_history,
            tutorial_grp_course_list: data.tutorial_grp_course_list,
            tutorial_grps_tutor_list: data.tutorial_grps_tutor_list,
        }
    }

    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.handle_creation_and_modification(),
                2 => self.assign_representative(),
                3 => self.show_group_information(),
                4 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn handle_creation_and_modification(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu1.display_and_get_choice() {
                1 => self.create_tutorial_group(),
                2 => self.remove_tutorial_group(),
                3 => self.merge_tutorial_group(),
                4 => self.customize_capacity(),
                5 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn count_courses(&self, group_id: &str) -> i32 {
        let codes: DList<String> = DList::new();
        for e in self.tutorial_grp_course_list.iter() {
            let e = e.borrow();
            if e.group_id == group_id && !codes.contains(&e.course_code) {
                codes.add(e.course_code.clone());
            }
        }
        codes.size()
    }

    /// The tutors of a group, for a course or without one.
    fn count_tutors(&self, group_id: &str) -> i32 {
        let tutor_ids: DList<String> = DList::new();
        for e in self.tutorial_grps_tutor_list.iter() {
            let e = e.borrow();
            if e.group_id == group_id && !tutor_ids.contains(&e.tutor_id) {
                tutor_ids.add(e.tutor_id.clone());
            }
        }
        for e in self.tutorial_grp_course_list.iter() {
            let e = e.borrow();
            if let Some(tutor_id) = &e.tutor_id {
                if e.group_id == group_id && !tutor_ids.contains(tutor_id) {
                    tutor_ids.add(tutor_id.clone());
                }
            }
        }
        tutor_ids.size()
    }

    /// The courses and tutors of a group go with it.
    fn remove_links(&self, group_id: &str) {
        for e in self.tutorial_grp_course_list.iter() {
            if e.borrow().group_id == group_id {
                self.tutorial_grp_course_list
                    .remove(self.tutorial_grp_course_list.position_of(&e));
            }
        }
        for e in self.tutorial_grps_tutor_list.iter() {
            if e.borrow().group_id == group_id {
                self.tutorial_grps_tutor_list
                    .remove(self.tutorial_grps_tutor_list.position_of(&e));
            }
        }
    }

    /// What the second group loses in a merge, because the first group has its own.
    fn describe_losses(&self, group1: &R<TutorialGroup>, group2: &R<TutorialGroup>) -> String {
        let mut losses = String::new();
        for e in self.tutorial_grp_course_list.iter() {
            let e = e.borrow();
            if e.group_id != group_id(group2) {
                continue;
            }
            let Some(same) = self.find_course(&group_id(group1), &e.course_code) else {
                continue;
            };
            let same = same.borrow();
            if let (Some(tutor1), Some(tutor2)) = (&same.tutor_id, &e.tutor_id) {
                if tutor1 != tutor2 {
                    losses.push_str(&format!(
                        "\nTutor {tutor1} keeps {}, and tutor {tutor2} loses it.",
                        e.course_code
                    ));
                }
            }
        }
        if let (Some(rep1), Some(rep2)) = (&group1.borrow().group_rep, &group2.borrow().group_rep) {
            if !rep1.jeq(rep2) {
                losses.push_str(&format!(
                    "\nStudent {} stays representative, and student {} does not.",
                    rep1.borrow().student_id,
                    rep2.borrow().student_id
                ));
            }
        }
        losses
    }

    /// Gives the courses and tutors of one group to another, each once.
    fn move_links(&self, from_id: &str, to_id: &str) {
        for e in self.tutorial_grp_course_list.iter() {
            if e.borrow().group_id != from_id {
                continue;
            }
            let course_code = e.borrow().course_code.clone();
            match self.find_course(to_id, &course_code) {
                None => e.borrow_mut().group_id = to_id.to_string(),
                Some(same) => {
                    let mut same = same.borrow_mut();
                    if same.tutor_id.is_none() {
                        same.tutor_id = e.borrow().tutor_id.clone();
                    }
                }
            }
        }
        for e in self.tutorial_grps_tutor_list.iter() {
            let tutor_id = e.borrow().tutor_id.clone();
            if e.borrow().group_id == from_id && !self.has_tutor(to_id, &tutor_id) {
                e.borrow_mut().group_id = to_id.to_string();
            }
        }
        // What the other group had already.
        self.remove_links(from_id);
    }

    fn find_course(
        &self,
        group_id: &str,
        course_code: &str,
    ) -> Option<R<TutorialGrpCourseAssociation>> {
        self.tutorial_grp_course_list
            .iter()
            .find(|e| e.borrow().group_id == group_id && e.borrow().course_code == course_code)
    }

    fn has_tutor(&self, group_id: &str, tutor_id: &str) -> bool {
        self.tutorial_grps_tutor_list
            .iter()
            .any(|e| e.borrow().group_id == group_id && e.borrow().tutor_id == tutor_id)
    }

    fn create_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Create Tutorial Group");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let question = Question::new("Number of group to add", " : ", Kind::Number);
        let no_of_group_to_add = read_count(&question);
        if !(1..=MAX_GROUPS_TO_ADD).contains(&no_of_group_to_add) {
            ui::message(&format!(
                "Number of groups must be from 1 to {MAX_GROUPS_TO_ADD}."
            ));
            return;
        }
        ui::next_slide();
        if ui::confirm_ui(&format!(
            "{no_of_group_to_add} new tutorial group(s) will be created."
        )) {
            // Groups are made only now, so a cancel uses up no IDs.
            let pid = programme_id(&programme);
            for _ in 0..no_of_group_to_add {
                let new_group = TutorialGroup::new(&pid);
                groups_of(&programme).add(new_group.clone());
                self.tutorial_group_list.add(new_group);
            }
            ui::note(&format!(
                "{no_of_group_to_add} Tutorial group(s) created successfully."
            ));
        } else {
            ui::message("Group creation cancelled.");
            ui::next_slide();
        }
    }

    fn show_groups(group_list: &DList<R<TutorialGroup>>) {
        let rule = "=".repeat(94);
        println(&rule);
        println(&format!(
            "| {} | {} | {} | {} | {} |",
            left("Group ID", 5),
            left("Capacity", 10),
            left("Group Representative", 30),
            left("Enrolled Students", 20),
            left("Programme", 10)
        ));
        println(&rule);
        print(&group_list.to_jstring());
        println(&rule);
    }

    fn remove_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Remove Tutorial Group");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        println("\nGroup List : ");
        Self::show_groups(&group_list);
        if group_list.is_empty() {
            ui::message("No group in the List.");
            return;
        }
        let Some(group_to_remove) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        ui::next_slide();
        let gid = group_id(&group_to_remove);
        if ui::confirm_removal_ui(&format!(
            "{}Tutorial Group {gid} will be removed.\n{} course(s) and {} tutor(s) will lose this group.",
            group_to_remove.borrow().details(),
            self.count_courses(&gid),
            self.count_tutors(&gid)
        )) {
            group_list.remove(group_list.position_of(&group_to_remove));
            self.tutorial_group_list
                .remove(self.tutorial_group_list.position_of(&group_to_remove));
            self.remove_links(&gid);
            // Its students can be queued again.
            for student in enrolled(&group_to_remove).iter() {
                self.waiting_list_history
                    .remove(self.waiting_list_history.position_of(&student));
            }
            ui::note(&format!("Tutorial Group {gid} is removed successfully. "));
        } else {
            ui::message("Group removal cancelled.");
        }
    }

    fn merge_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Tutorial Group Merger");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        println("\nGroup List : ");
        Self::show_groups(&group_list);
        if group_list.is_empty() {
            ui::message("No group(s) in the list.");
            return;
        }
        let Some(group1) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        let group2 = match get_other_group(&group_list, &group1) {
            Some(g) if !Rc::ptr_eq(&g, &group1) => g,
            _ => {
                ui::message("Group not found or duplicate group.");
                return;
            }
        };
        let question = Question::new("Enter New Capacity For Merged Group", " : ", Kind::Number);
        let capacity = read_count(&question);
        if !is_capacity(capacity) {
            return;
        }
        if !ui::confirm_removal_ui(&format!(
            "Tutorial Groups {} and {} will be merged. {}",
            group_id(&group1),
            group_id(&group2),
            self.describe_losses(&group1, &group2)
        )) {
            ui::message("Merge cancelled. ");
            return;
        }
        let total_enrolled_students = enrolled(&group1)
            .size()
            .wrapping_add(enrolled(&group2).size());
        if total_enrolled_students > capacity {
            ui::message("Merge failed: Total enrolled students exceed capacity.");
            return;
        }
        let merged_group = TutorialGroup::new(&programme_id(&programme));
        let merge_student_list = combine(&enrolled(&group1), &enrolled(&group2));
        {
            let mut m = merged_group.borrow_mut();
            m.enrolled_students = merge_student_list;
            m.capacity = capacity;
            // The first group's one, or else the second's.
            m.group_rep = match group1.borrow().group_rep.clone() {
                Some(rep) => Some(rep),
                None => group2.borrow().group_rep.clone(),
            };
        }
        let merged_id = group_id(&merged_group);
        groups_of(&programme).add(merged_group.clone());
        self.tutorial_group_list.add(merged_group);
        group_list.remove(group_list.position_of(&group1));
        self.tutorial_group_list
            .remove(self.tutorial_group_list.position_of(&group1));
        group_list.remove(group_list.position_of(&group2));
        self.tutorial_group_list
            .remove(self.tutorial_group_list.position_of(&group2));
        self.move_links(&group_id(&group1), &merged_id);
        self.move_links(&group_id(&group2), &merged_id);
        ui::message(" Merge successful.");
    }

    fn customize_capacity(&self) {
        ui::next_slide();
        ui::title("Set New Capacity");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        println("\nGroup List : ");
        Self::show_groups(&group_list);
        if group_list.is_empty() {
            ui::message("No group in the List.");
            return;
        }
        let Some(group_to_customize) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        let current = group_to_customize.borrow().capacity.to_string();
        let question = Question::new("Enter new capacity", ": ", Kind::Number).current(&current);
        let new_capacity = read_count(&question);
        if !is_capacity(new_capacity) {
            return;
        }
        let enrolled_count = enrolled(&group_to_customize).size();
        if new_capacity < enrolled_count {
            ui::message(&format!(
                "Capacity cannot be below the {enrolled_count} enrolled student(s)."
            ));
            return;
        }
        ui::next_slide();
        let gid = group_id(&group_to_customize);
        if ui::confirm_ui(&format!(
            "{}The capacity of tutorial Group {gid} will be customized.",
            group_to_customize.borrow().details()
        )) {
            group_to_customize.borrow_mut().capacity = new_capacity;
            ui::note(&format!(
                "The capacity of tutorial Group {gid} has been customized to {new_capacity}."
            ));
        } else {
            ui::message("Customization cancelled.");
        }
    }

    fn assign_representative(&mut self) {
        let mut exit = false;
        while !exit {
            match self.sub_menu2.display_and_get_choice() {
                1 => self.add_representative(),
                2 => self.modify_representative(),
                3 => self.remove_representative(),
                4 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn add_representative(&self) {
        ui::next_slide();
        ui::title("Assign Group Representative");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        if group_list.is_empty() {
            ui::message("No group in the List.");
            return;
        }
        let Some(group) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        let group_students = enrolled(&group);
        show_student_list(&group_students, true);
        let Some(student_to_rep) = get_student(&group_students) else {
            ui::message("Student not found.");
            return;
        };
        ui::next_slide();
        let gid = group_id(&group);
        if ui::confirm_ui(&format!(
            "{}{} will be assigned as group representative of {gid}",
            student_details(&student_to_rep),
            student_name(&student_to_rep)
        )) {
            group.borrow_mut().group_rep = Some(student_to_rep);
            ui::message(&format!(
                "\nGroup representative of {gid} is assigned successfully. "
            ));
        } else {
            ui::message("Group Representative Assignment cancelled.");
        }
    }

    fn remove_representative(&self) {
        ui::next_slide();
        ui::title("Remove Group Representative");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        if group_list.is_empty() {
            ui::message("No group in the List.");
            return;
        }
        let Some(group) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        ui::next_slide();
        let group_rep = group.borrow().group_rep.clone();
        let Some(group_rep) = group_rep else {
            ui::message("Group representative not found.");
            return;
        };
        let gid = group_id(&group);
        if ui::confirm_removal_ui(&format!(
            "{} will be removed as group representative of {gid}",
            student_details(&group_rep)
        )) {
            group.borrow_mut().group_rep = None;
            ui::message(&format!(
                " Group representative of {gid} is removed successfully. "
            ));
        } else {
            ui::message("Group Representative removal cancelled.");
        }
    }

    fn modify_representative(&self) {
        ui::next_slide();
        ui::title("Change Group Representative");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let group_list = groups_of(&programme);
        if group_list.is_empty() {
            ui::message("No group in the List.");
            return;
        }
        let Some(group) = get_tutorial_group(&group_list) else {
            ui::message("Group not found.");
            return;
        };
        let group_students = enrolled(&group);
        let group_rep = group.borrow().group_rep.clone();
        let Some(group_rep) = group_rep else {
            ui::message("Group representative not found.");
            return;
        };
        let gid = group_id(&group);
        ui::next_slide();
        ui::title(&format!("Group Representative of {gid}"));
        println(&student_details(&group_rep));
        ui::next_slide();
        ui::title("New Representative");
        show_student_list(&group_students, true);
        let students = choices::students(&group_students);
        let rep_id = group_rep.borrow().student_id.clone();
        let student_to_rep = find_student(&group_students, choices::without(students, &[rep_id]));
        let current = group.borrow().group_rep.clone();
        let student_to_rep = match (student_to_rep, current) {
            (Some(s), Some(c)) if Rc::ptr_eq(&s, &c) => None,
            (s, _) => s,
        };
        let Some(student_to_rep) = student_to_rep else {
            ui::message("Student not found or duplicate student.");
            return;
        };
        ui::next_slide();
        if ui::confirm_ui(&format!(
            "{}{} will be assigned as new group representative of {gid}",
            student_details(&student_to_rep),
            student_name(&student_to_rep)
        )) {
            group.borrow_mut().group_rep = Some(student_to_rep);
            ui::message(&format!(
                " New group representative of {gid} is assigned successfully."
            ));
        } else {
            ui::message("Group Representative Assignment cancelled.");
        }
    }

    fn show_group_information(&self) {
        if !self.tutorial_group_list.is_empty() || !self.programme_list.is_empty() {
            self.show_group_list();
        }
        ui::exit();
    }

    /// `TutorialGroupAdministrationUI.showGroupList`.
    fn show_group_list(&self) {
        let mut exit = false;
        while !exit {
            self.tutorial_group_list.sort();
            ui::next_slide();
            ui::title("Show Tutorial Group List");
            println("*Sorted by registered date*");
            let select = ui::choose(&["List all groups", "List groups by programme"], "Exit");
            match select.as_str() {
                "1" => {
                    ui::next_slide();
                    ui::title("All Tutorial Group");
                    Self::show_groups(&self.tutorial_group_list);
                    ui::press_to_cont();
                }
                "2" => {
                    ui::next_slide();
                    if let Some(programme) = get_programme(&self.programme_list) {
                        ui::next_slide();
                        ui::title(&format!(
                            "Tutorial Groups For Programme {}",
                            programme_id(&programme)
                        ));
                        let groups = groups_of(&programme);
                        groups.sort();
                        Self::show_groups(&groups);
                        ui::press_to_cont();
                    } else {
                        ui::message("Programme not found.");
                    }
                }
                _ => exit = true,
            }
        }
    }
}

// ========================================== TutorialGroupStudentManagement

struct TutorialGroupStudentManagement {
    menu: Menu,
    sub_menu: Menu,
    student_list: DList<R<Student>>,
    programme_list: DList<R<Programme>>,
    waiting_list_history: DList<R<Student>>,
}

/// `TutorialGroupStudentManagementUI.nextStudent()`.
fn next_student() -> bool {
    ui::yes_or_no("Continue?", false)
}

impl TutorialGroupStudentManagement {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.add_student_to_tutorial_group(),
                2 => self.remove_student_from_tutorial_group(),
                3 => self.change_tutorial_group_for_student(),
                4 => self.list_all_students_in_tutorial_group(),
                5 => self.search_student_in_tutorial_group(),
                6 => self.manage_waiting_list(),
                7 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    /// The opening of most actions: a programme, then one of its groups.
    fn programme_and_group(&self) -> Option<(R<Programme>, R<TutorialGroup>)> {
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return None;
        };
        let Some(group) = get_tutorial_group(&groups_of(&programme)) else {
            ui::message("Tutorial Group not found.");
            return None;
        };
        Some((programme, group))
    }

    fn add_student_to_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Add Student To Tutorial Group");
        let Some((programme, group)) = self.programme_and_group() else {
            return;
        };
        let queue = programme.borrow().waiting_list_queue.clone();
        if queue.is_empty() {
            ui::message("Waiting list queue is empty.");
            return;
        }
        let gid = group_id(&group);
        let pid = programme_id(&programme);
        loop {
            let Some(student_to_add) = queue.peek() else {
                ui::message("Waiting list queue is empty.");
                break;
            };
            let (size, capacity) = {
                let g = group.borrow();
                (g.enrolled_students.size(), g.capacity)
            };
            if size >= capacity {
                ui::message("Out of capacity. ");
                break;
            }
            if ui::confirm_ui(&format!(
                "{}{} will be added to tutorial group {gid}",
                student_details(&student_to_add),
                student_name(&student_to_add)
            )) {
                queue.dequeue();
                enrolled(&group).add(student_to_add);
                ui::note(&format!(
                    "Student added successfully to tutorial group {gid} Of Programme {pid}"
                ));
            } else {
                ui::message("Adding student to tutorial group is cancelled.");
            }
            if !next_student() {
                break;
            }
        }
    }

    fn remove_student_from_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Remove Student From Tutorial Group");
        let Some((programme, group)) = self.programme_and_group() else {
            return;
        };
        let selected_student_list = enrolled(&group);
        show_student_list(&selected_student_list, false);
        let Some(student_to_remove) = get_student(&selected_student_list) else {
            ui::message("Student not found.");
            return;
        };
        let gid = group_id(&group);
        if ui::confirm_removal_ui(&format!(
            "{}{} will be removed from tutorial group {gid}",
            student_details(&student_to_remove),
            student_name(&student_to_remove)
        )) {
            enrolled(&group).remove(selected_student_list.position_of(&student_to_remove));
            if is_rep(&group, &student_to_remove) {
                group.borrow_mut().group_rep = None;
            }
            // The student can be queued again.
            self.waiting_list_history
                .remove(self.waiting_list_history.position_of(&student_to_remove));
            ui::note(&format!(
                "Student is removed successfully from tutorial group {gid} Of Programme {}",
                programme_id(&programme)
            ));
        } else {
            ui::message("Removing Student from tutorial group is cancelled.");
        }
    }

    fn change_tutorial_group_for_student(&self) {
        ui::next_slide();
        ui::title("Change Tutorial Group For Student");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        let Some(group1) = get_tutorial_group(&groups_of(&programme)) else {
            ui::message("Tutorial Group not found.");
            return;
        };
        let selected_student_list = enrolled(&group1);
        let Some(student_to_change) = get_student(&selected_student_list) else {
            ui::message("Student not found.");
            return;
        };
        println("Change to : ");
        let group2 = get_other_group(&groups_of(&programme), &group1);
        if group2.as_ref().is_some_and(|g| Rc::ptr_eq(g, &group1)) {
            ui::message(&format!(
                "Student is already in tutorial group {}.",
                group_id(&group1)
            ));
            return;
        }
        let Some(group2) = group2 else {
            ui::message("Tutorial Group not found.");
            return;
        };
        let (size2, capacity2) = {
            let g = group2.borrow();
            (g.enrolled_students.size(), g.capacity)
        };
        if size2 >= capacity2 {
            ui::message("Out of capacity. ");
            return;
        }
        if ui::confirm_ui(&format!(
            "{}{} will be changed from tutorial group {} to {}",
            student_details(&student_to_change),
            student_name(&student_to_change),
            group_id(&group1),
            group_id(&group2)
        )) {
            enrolled(&group2).add(student_to_change.clone());
            enrolled(&group1).remove(selected_student_list.position_of(&student_to_change));
            if is_rep(&group1, &student_to_change) {
                group1.borrow_mut().group_rep = None;
            }
            ui::note(&format!(
                "Student is changed successfully to tutorial group {} Of Programme {}",
                group_id(&group2),
                programme_id(&programme)
            ));
        } else {
            ui::message("Changing tutorial groups for student is cancelled.");
        }
    }

    fn list_all_students_in_tutorial_group(&self) {
        ui::next_slide();
        ui::title("List All Students");
        let Some((_, group)) = self.programme_and_group() else {
            return;
        };
        let selected_student_list = enrolled(&group);
        if selected_student_list.is_empty() {
            ui::message("Student not found.");
        } else {
            show_student_list(&selected_student_list, false);
            ui::press_to_cont();
        }
    }

    fn search_student_in_tutorial_group(&self) {
        ui::next_slide();
        ui::title("Search Student");
        let Some((_, group)) = self.programme_and_group() else {
            return;
        };
        if let Some(student) = get_student(&enrolled(&group)) {
            println(&student_details(&student));
            ui::press_to_cont();
        } else {
            ui::message("Student not found.");
        }
    }

    fn manage_waiting_list(&mut self) {
        ui::next_slide();
        let mut exit = false;
        while !exit {
            match self.sub_menu.display_and_get_choice() {
                1 => self.add_to_waiting_list(),
                2 => {
                    ui::next_slide();
                    ui::title("View Waiting List Queue");
                    if let Some(programme) = get_programme(&self.programme_list) {
                        let size = programme.borrow().waiting_list_queue.size();
                        if size > 0 {
                            println(&format!("Waiting list queue: {size}"));
                        } else {
                            ui::message(" No Students are in the queue.");
                        }
                    } else {
                        ui::message("Programme not found.");
                    }
                }
                3 => exit = true,
                _ => {}
            }
        }
    }

    fn add_to_waiting_list(&self) {
        ui::next_slide();
        ui::title("Add Students To Waiting List Queue");
        let Some(programme) = get_programme(&self.programme_list) else {
            ui::message("Programme not found.");
            return;
        };
        if self.student_list.is_empty() {
            ui::message("Students not found.");
            return;
        }
        let pid = programme_id(&programme);
        let eligible_students: DList<R<Student>> = DList::new();
        let mut asked = false;
        for student in self.student_list.iter() {
            if student.borrow().reg.chosen_programme == pid {
                eligible_students.add(student);
            }
        }
        let mut waited = ids_of(&self.waiting_list_history);
        for student in eligible_students.iter() {
            let student_id = student.borrow().student_id.clone();
            if !waited.contains(&student_id) {
                asked = true;
                if ui::confirm_ui(&format!(
                    "{}{} will be added to waiting list queue.",
                    student_details(&student),
                    student_name(&student)
                )) {
                    programme
                        .borrow()
                        .waiting_list_queue
                        .enqueue(student.clone());
                    self.waiting_list_history.add(student);
                    waited.insert(student_id);
                    ui::note("Student added to waiting list.");
                } else {
                    ui::message("Action cancelled.");
                }
                if !next_student() {
                    break;
                }
            }
        }
        if !asked {
            ui::message("Student Not found.");
        }
    }
}

// =========================================== TutorialGroupManagementReport

struct TutorialGroupManagementReport {
    menu: Menu,
    tutorial_group_list: DList<R<TutorialGroup>>,
    programme_list: DList<R<Programme>>,
}

/// `String.format(" %-35s %-3d ", label, n)`.
fn report_row(label: &str, n: i64) -> String {
    format!(" {} {} ", left(label, 35), left(&n.to_string(), 3))
}

impl TutorialGroupManagementReport {
    fn run(&mut self) {
        let mut exit = false;
        while !exit {
            match self.menu.display_and_get_choice() {
                1 => self.generate_tutorial_group_summary_report(),
                2 => self.generate_student_waiting_list_report(),
                3 => exit = true,
                _ => {}
            }
        }
        ui::exit();
    }

    fn generate_tutorial_group_summary_report(&self) {
        ui::next_slide();
        println(
            "+------------------------- Tutorial Group Summary Report -------------------------+",
        );
        let grand_total_groups = self.tutorial_group_list.size();
        let mut grant_total_capacity: i64 = 0;
        let mut grant_total_enrolled_students: i32 = 0;
        println(&format!("\nTotal Tutorial Groups : {grand_total_groups}"));
        println("\nTutorial Groups By Programme : ");
        for programme in self.programme_list.iter() {
            let mut total_groups: i32 = 0;
            // An older data file can have capacities up to the largest int.
            let mut total_capacity: i64 = 0;
            let mut total_enrolled_students: i32 = 0;
            println(&format!(
                "\n{} {} ",
                left("Programme ", 10),
                left(&programme_id(&programme), 10)
            ));
            println("===============");
            for group in groups_of(&programme).iter() {
                let g = group.borrow();
                total_groups = total_groups.wrapping_add(1);
                total_capacity = total_capacity.wrapping_add(i64::from(g.capacity));
                total_enrolled_students =
                    total_enrolled_students.wrapping_add(g.enrolled_students.size());
            }
            println(&report_row(
                "Total Number of Tutorial Groups  : ",
                i64::from(total_groups),
            ));
            println(&report_row(
                "Total Capacity of Tutorial Groups: ",
                total_capacity,
            ));
            println(&report_row(
                "Total Number of Enrolled Students: ",
                i64::from(total_enrolled_students),
            ));
            println("-------------------------------------------\n");
            grant_total_capacity = grant_total_capacity.wrapping_add(total_capacity);
            grant_total_enrolled_students =
                grant_total_enrolled_students.wrapping_add(total_enrolled_students);
        }
        println(&left(" Overall Summary", 20));
        println("------------------------------------------------");
        println(&report_row(
            "Total Number of All Tutorial Groups   : ",
            i64::from(grand_total_groups),
        ));
        println(&report_row(
            "Total Capacity of All Tutorial Groups : ",
            grant_total_capacity,
        ));
        println(&report_row(
            "Total Number of All Enrolled Students : ",
            i64::from(grant_total_enrolled_students),
        ));
        println("------------------------------------------------\n");
        println(
            "+--------------------------------- End Of Report ---------------------------------+",
        );
        ui::press_to_cont();
    }

    fn generate_student_waiting_list_report(&self) {
        ui::next_slide();
        println(
            "+-------------------------- Student Waiting List Report --------------------------+",
        );
        let mut total_waiting_list_queue: i32 = 0;
        println("\nTotal Of Students In Waiting List Queue :\n");
        for programme in self.programme_list.iter() {
            let waiting_list_size = programme.borrow().waiting_list_queue.size();
            println(&format!(
                "{} {} {}",
                left("Programme ", 10),
                left(&programme_id(&programme), 10),
                right(&waiting_list_size.to_string(), 3)
            ));
            total_waiting_list_queue = total_waiting_list_queue.wrapping_add(waiting_list_size);
        }
        println("---------------------------------------------");
        println(&format!(
            "{} {}\n",
            left("Overall       ", 21),
            right(&total_waiting_list_queue.to_string(), 3)
        ));
        println(
            "+--------------------------------- End Of Report ---------------------------------+",
        );
        ui::press_to_cont();
    }
}
