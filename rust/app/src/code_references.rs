//! `control.CodeReferences`: everything outside the faculties that stores a
//! programme ID or a course code, or that depends on a programme. These
//! records follow a change to one.

use crate::entity::{Faculty, Programme, R};
use crate::university::University;
use std::rc::Rc;

pub struct CodeReferences {
    university: University,
}

/// Replaces `field` with `new` when it holds `old`.
fn rename(field: &mut String, old: &str, new: &str) {
    if field == old {
        *field = new.to_string();
    }
}

impl CodeReferences {
    pub fn new(university: University) -> Self {
        Self { university }
    }

    /// Whether a faculty other than this one has a course with this code.
    pub fn is_course_elsewhere(&self, faculty: &R<Faculty>, course_code: &str) -> bool {
        for other in self.university.faculty_list.iter() {
            if Rc::ptr_eq(&other, faculty) {
                continue;
            }
            let courses = other.borrow().course_list.clone();
            if courses
                .iter()
                .any(|c| c.borrow().course_code == course_code)
            {
                return true;
            }
        }
        false
    }

    pub fn rename_programme(&self, old_id: &str, new_id: &str) {
        let u = &self.university;
        for registrant in u.registrant_queue.iter() {
            rename(
                &mut registrant.borrow_mut().chosen_programme,
                old_id,
                new_id,
            );
        }
        for registrant in u.rejected_list.iter() {
            rename(
                &mut registrant.borrow_mut().chosen_programme,
                old_id,
                new_id,
            );
        }
        for list in [&u.student_list, &u.black_list, &u.removed_list] {
            for student in list.iter() {
                rename(
                    &mut student.borrow_mut().reg.chosen_programme,
                    old_id,
                    new_id,
                );
            }
        }
        for group in u.tutorial_group_list.iter() {
            rename(&mut group.borrow_mut().programme_id, old_id, new_id);
        }
    }

    /// Before a programme is removed: the students in its queue can be queued
    /// again.
    pub fn clear_queue(&self, programme: &R<Programme>) {
        let history = &self.university.waiting_list_history;
        while let Some(student) = programme.borrow().waiting_list_queue.dequeue() {
            history.remove(history.position_of(&student));
        }
    }

    pub fn rename_course(&self, old_code: &str, new_code: &str) {
        let u = &self.university;
        for e in u.student_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
        for e in u.tutor_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
        for e in u.tutorial_grp_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
    }
}
