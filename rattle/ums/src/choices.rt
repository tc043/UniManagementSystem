//! The records that a question takes, for a front end to offer where the
//! console wants an ID typed. Java has no counterpart.

use crate::entity::{Course, Programme, Student, Tutor, TutorialGroup, R};
use crate::java::DList;
use crate::ui::Choice;

pub fn students(list: &DList<R<Student>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for s in list.iter() {
        let s = s.borrow();
        let label = format!("{}, {}", s.reg.name, s.reg.chosen_programme);
        found.push(Choice::new(&s.student_id, &label));
    }
    found
}

pub fn programmes(list: &DList<R<Programme>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for p in list.iter() {
        let p = p.borrow();
        found.push(Choice::new(&p.programme_id, &p.programme_name));
    }
    found
}

pub fn courses(list: &DList<R<Course>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for c in list.iter() {
        let c = c.borrow();
        found.push(Choice::new(&c.course_code, &c.course_name));
    }
    found
}

/// The courses with these codes, each once. `courses` is where their names
/// are; a course that was removed has none.
pub fn courses_with(codes: &DList<String>, courses: &DList<R<Course>>) -> Vec<Choice> {
    let mut found: Vec<Choice> = Vec::new();
    for code in codes.iter() {
        if found.iter().any(|choice| choice.answer == code) {
            continue;
        }
        let mut name = String::new();
        for c in courses.iter() {
            let c = c.borrow();
            if c.course_code == code {
                name = c.course_name.clone();
            }
        }
        found.push(Choice::new(&code, &name));
    }
    found
}

/// The choices without the ones that the program would refuse.
pub fn without(choices: Vec<Choice>, refused: &[String]) -> Vec<Choice> {
    let mut left = Vec::new();
    for choice in choices {
        if !refused.contains(&choice.answer) {
            left.push(choice);
        }
    }
    left
}

pub fn groups(list: &DList<R<TutorialGroup>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for g in list.iter() {
        let g = g.borrow();
        let label = format!(
            "{}, {} of {} students",
            g.programme_id,
            g.enrolled_students.size(),
            g.capacity
        );
        found.push(Choice::new(&g.group_id, &label));
    }
    found
}

pub fn tutors(list: &DList<R<Tutor>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for t in list.iter() {
        let t = t.borrow();
        found.push(Choice::new(&t.tutor_id, &t.tutor_name));
    }
    found
}

pub fn tutor_names(list: &DList<R<Tutor>>) -> Vec<Choice> {
    let mut found = Vec::new();
    for t in list.iter() {
        let t = t.borrow();
        found.push(Choice::new(&t.tutor_name, &t.tutor_id));
    }
    found
}

/// The tutors' education levels, each once.
pub fn education_levels(list: &DList<R<Tutor>>) -> Vec<Choice> {
    let mut found: Vec<Choice> = Vec::new();
    for t in list.iter() {
        let level = t.borrow().education_level.clone();
        if !found.iter().any(|choice| choice.answer == level) {
            found.push(Choice::new(&level, &level));
        }
    }
    found
}
