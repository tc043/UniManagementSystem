//! `control.CodeReferences`: everything outside the faculties that stores a
//! programme ID or a course code, or that depends on a programme. These
//! records follow a change to one.

use crate::entity::{Programme, R};
use crate::university::University;
use std::collections::HashMap;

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
        // How often each one is in the queue: more than once only in an edited
        // data file.
        let mut leaving: HashMap<String, i32> = HashMap::new();
        while let Some(student) = programme.borrow().waiting_list_queue.dequeue() {
            let id = student.borrow().student_id.clone();
            let times = leaving.get(&id).copied().unwrap_or(0);
            leaving.insert(id, times.wrapping_add(1));
        }
        let history = &self.university.waiting_list_history;
        let mut staying = Vec::new();
        for student in history.iter() {
            let id = student.borrow().student_id.clone();
            let times = leaving.get(&id).copied().unwrap_or(0);
            if times == 0 {
                staying.push(student);
            } else {
                leaving.insert(id, times.wrapping_sub(1));
            }
        }
        history.clear();
        for student in staying {
            history.add(student);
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
