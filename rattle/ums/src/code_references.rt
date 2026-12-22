//! `control.CodeReferences`: everything outside the faculties that stores a
//! programme ID or a course code. When one is renamed, these records follow.

use crate::entity::{
    Registrant, Student, StudentCourseAssociation, TutorCourseAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::{DList, Queue};

pub struct CodeReferences {
    pub registrant_queue: Queue<R<Registrant>>,
    pub rejected_list: DList<R<Registrant>>,
    pub student_list: DList<R<Student>>,
    pub black_list: DList<R<Student>>,
    pub removed_list: DList<R<Student>>,
    pub tutorial_group_list: DList<R<TutorialGroup>>,
    pub student_course_list: DList<R<StudentCourseAssociation>>,
    pub tutor_course_list: DList<R<TutorCourseAssociation>>,
    pub tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
}

/// Replaces `field` with `new` when it holds `old`.
fn rename(field: &mut String, old: &str, new: &str) {
    if field == old {
        *field = new.to_string();
    }
}

impl CodeReferences {
    pub fn rename_programme(&self, old_id: &str, new_id: &str) {
        // The queue has no iterator: take each registrant out and put it back.
        for _ in 0..self.registrant_queue.size() {
            if let Some(registrant) = self.registrant_queue.dequeue() {
                rename(
                    &mut registrant.borrow_mut().chosen_programme,
                    old_id,
                    new_id,
                );
                self.registrant_queue.enqueue(registrant);
            }
        }
        for registrant in self.rejected_list.iter() {
            rename(
                &mut registrant.borrow_mut().chosen_programme,
                old_id,
                new_id,
            );
        }
        for list in [&self.student_list, &self.black_list, &self.removed_list] {
            for student in list.iter() {
                rename(
                    &mut student.borrow_mut().reg.chosen_programme,
                    old_id,
                    new_id,
                );
            }
        }
        for group in self.tutorial_group_list.iter() {
            rename(&mut group.borrow_mut().programme_id, old_id, new_id);
        }
    }

    pub fn rename_course(&self, old_code: &str, new_code: &str) {
        for e in self.student_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
        for e in self.tutor_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
        for e in self.tutorial_grp_course_list.iter() {
            rename(&mut e.borrow_mut().course_code, old_code, new_code);
        }
    }
}
