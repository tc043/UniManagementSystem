//! `control.CodeReferences`: everything outside the faculties that stores a
//! programme ID or a course code, or that depends on a programme. These
//! records follow a change to one.

use crate::entity::{Faculty, Programme, Student, TutorialGrpCourseAssociation, R};
use crate::java::DList;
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

fn has_course(faculty: &R<Faculty>, course_code: &str) -> bool {
    let courses = faculty.borrow().course_list.clone();
    let mut courses = courses.iter();
    courses.any(|course| course.borrow().course_code == course_code)
}

fn has_programme(faculty: &R<Faculty>, programme_id: &str) -> bool {
    let programmes = faculty.borrow().programme_list.clone();
    let mut programmes = programmes.iter();
    programmes.any(|programme| programme.borrow().programme_id == programme_id)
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
            if has_course(&other, course_code) {
                return true;
            }
        }
        false
    }

    /// Who and what belongs to a programme, or `None` if there is nothing. It
    /// has to stay then.
    pub fn what_programme_has(&self, programme_id: &str) -> Option<String> {
        let u = &self.university;
        let mut students = 0;
        for list in [&u.student_list, &u.black_list] {
            for student in list.iter() {
                if student.borrow().reg.chosen_programme == programme_id {
                    students += 1;
                }
            }
        }
        let mut registrants = 0;
        for registrant in u.registrant_queue.iter() {
            if registrant.borrow().chosen_programme == programme_id {
                registrants += 1;
            }
        }
        let mut groups = 0;
        for group in u.tutorial_group_list.iter() {
            if group.borrow().programme_id == programme_id {
                groups += 1;
            }
        }
        if students == 0 && registrants == 0 && groups == 0 {
            return None;
        }
        Some(format!(
            "{students} student(s), {registrants} registrant(s) and {groups} tutorial group(s)"
        ))
    }

    /// How many students on the roll and on the blacklist take a course of
    /// this faculty.
    pub fn count_students(&self, faculty: &R<Faculty>, course_code: &str) -> i32 {
        let u = &self.university;
        let mut count = 0;
        for student in DList::combine(&u.student_list, &u.black_list).iter() {
            let student = student.borrow();
            if self.takes(&student, course_code)
                && !self.takes_elsewhere(&student, faculty, course_code)
            {
                count += 1;
            }
        }
        count
    }

    fn takes(&self, student: &Student, course_code: &str) -> bool {
        for e in self.university.student_course_list.iter() {
            let e = e.borrow();
            if e.course_code == course_code && e.student_id == student.student_id {
                return true;
            }
        }
        false
    }

    /// In an older data file both faculties may use a code. It means the
    /// course of the student's own faculty.
    fn takes_elsewhere(&self, student: &Student, faculty: &R<Faculty>, course_code: &str) -> bool {
        for other in self.university.faculty_list.iter() {
            if !Rc::ptr_eq(&other, faculty)
                && has_course(&other, course_code)
                && has_programme(&other, &student.reg.chosen_programme)
            {
                return true;
            }
        }
        false
    }

    /// How many times a course is assigned to a tutor or a tutorial group.
    pub fn count_assignments(&self, course_code: &str) -> i32 {
        let u = &self.university;
        let mut count = 0;
        for e in u.tutor_course_list.iter() {
            if e.borrow().course_code == course_code {
                count += 1;
            }
        }
        for e in u.tutorial_grp_course_list.iter() {
            if e.borrow().course_code == course_code {
                count += 1;
            }
        }
        count
    }

    pub fn remove_assignments(&self, course_code: &str) {
        let tutor_courses = &self.university.tutor_course_list;
        for e in tutor_courses.iter() {
            if e.borrow().course_code == course_code {
                tutor_courses.remove(tutor_courses.position_of(&e));
            }
        }
        let group_courses = &self.university.tutorial_grp_course_list;
        for e in group_courses.iter() {
            if e.borrow().course_code == course_code {
                group_courses.remove(group_courses.position_of(&e));
            }
        }
    }

    /// The rows of the tutorial groups of a programme that have a course.
    pub fn groups_with_course(
        &self,
        programme_id: &str,
        course_code: &str,
    ) -> DList<R<TutorialGrpCourseAssociation>> {
        let u = &self.university;
        let rows = DList::new();
        for group in u.tutorial_group_list.iter() {
            let group = group.borrow();
            if group.programme_id != programme_id {
                continue;
            }
            for e in u.tutorial_grp_course_list.iter() {
                let hit = {
                    let e = e.borrow();
                    e.group_id == group.group_id && e.course_code == course_code
                };
                if hit {
                    rows.add(e);
                }
            }
        }
        rows
    }

    pub fn remove_from_groups(&self, rows: &DList<R<TutorialGrpCourseAssociation>>) {
        let group_courses = &self.university.tutorial_grp_course_list;
        for e in rows.iter() {
            group_courses.remove(group_courses.position_of(&e));
        }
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
        for e in u.student_course_history.iter() {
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
