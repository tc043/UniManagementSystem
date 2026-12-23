//! `control.CodeReferences`: everything outside the faculties that stores a
//! programme ID or a course code, or that depends on a programme. These
//! records follow a change to one.

use crate::entity::{
    combine, Faculty, Programme, StudentCourseAssociation, TutorCourseAssociation,
    TutorialGrpCourseAssociation, R,
};
use crate::java::DList;
use crate::university::University;
use std::collections::HashSet;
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

/// The overload of `renameCourse` for one list of enrolments.
fn rename_enrolments(
    enrolments: &DList<R<StudentCourseAssociation>>,
    students_elsewhere: &HashSet<String>,
    old_code: &str,
    new_code: &str,
) {
    for e in enrolments.iter() {
        let mut e = e.borrow_mut();
        if !students_elsewhere.contains(&e.student_id) {
            rename(&mut e.course_code, old_code, new_code);
        }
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
            if has_course(&other, course_code) {
                return true;
            }
        }
        false
    }

    /// In an older data file both faculties may use a code. It then means the
    /// course of one's own faculty. These are the programmes for which it is
    /// not the course of this faculty.
    fn programmes_elsewhere(&self, faculty: &R<Faculty>, course_code: &str) -> HashSet<String> {
        let mut ids = HashSet::new();
        for other in self.university.faculty_list.iter() {
            if !Rc::ptr_eq(&other, faculty) && has_course(&other, course_code) {
                for programme in other.borrow().programme_list.iter() {
                    ids.insert(programme.borrow().programme_id.clone());
                }
            }
        }
        ids
    }

    /// The IDs of the tutorial groups for which it is not the course of this
    /// faculty either.
    fn groups_elsewhere(&self, faculty: &R<Faculty>, course_code: &str) -> HashSet<String> {
        let programmes = self.programmes_elsewhere(faculty, course_code);
        let mut ids = HashSet::new();
        for group in self.university.tutorial_group_list.iter() {
            let group = group.borrow();
            if programmes.contains(&group.programme_id) {
                ids.insert(group.group_id.clone());
            }
        }
        ids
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
        let mut takers = HashSet::new();
        for e in u.student_course_list.iter() {
            let e = e.borrow();
            if e.course_code == course_code {
                takers.insert(e.student_id.clone());
            }
        }
        let elsewhere = self.programmes_elsewhere(faculty, course_code);
        let mut count = 0;
        for student in combine(&u.student_list, &u.black_list).iter() {
            let student = student.borrow();
            if takers.contains(&student.student_id)
                && !elsewhere.contains(&student.reg.chosen_programme)
            {
                count += 1;
            }
        }
        count
    }

    /// How many times a course is assigned to a tutor or a tutorial group. A
    /// tutor's row does not say which faculty's course it means, so it does not
    /// count when another faculty has the code too.
    pub fn count_assignments(&self, faculty: &R<Faculty>, course_code: &str) -> i32 {
        let u = &self.university;
        let mut count = 0;
        if !self.is_course_elsewhere(faculty, course_code) {
            for e in u.tutor_course_list.iter() {
                if e.borrow().course_code == course_code {
                    count += 1;
                }
            }
        }
        let elsewhere = self.groups_elsewhere(faculty, course_code);
        for e in u.tutorial_grp_course_list.iter() {
            let e = e.borrow();
            if e.course_code == course_code && !elsewhere.contains(&e.group_id) {
                count += 1;
            }
        }
        count
    }

    /// Removes what `count_assignments` counts.
    pub fn remove_assignments(&self, faculty: &R<Faculty>, course_code: &str) {
        let tutor_courses = &self.university.tutor_course_list;
        if !self.is_course_elsewhere(faculty, course_code) {
            for e in tutor_courses.iter() {
                if e.borrow().course_code == course_code {
                    tutor_courses.remove(tutor_courses.position_of(&e));
                }
            }
        }
        let elsewhere = self.groups_elsewhere(faculty, course_code);
        let group_courses = &self.university.tutorial_grp_course_list;
        for e in group_courses.iter() {
            let goes = {
                let e = e.borrow();
                e.course_code == course_code && !elsewhere.contains(&e.group_id)
            };
            if goes {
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

    /// Gives a course of this faculty another code. When another faculty has
    /// the old code too, only what is of this faculty's programmes changes. The
    /// tutors stay with the other course then, and those of this faculty's
    /// groups get the new one as well. Returns how many tutors stay.
    pub fn rename_course(&self, faculty: &R<Faculty>, old_code: &str, new_code: &str) -> usize {
        if old_code == new_code {
            return 0;
        }
        let u = &self.university;
        let programmes = self.programmes_elsewhere(faculty, old_code);
        let mut students_elsewhere = HashSet::new();
        for student in combine(&combine(&u.student_list, &u.black_list), &u.removed_list).iter() {
            let student = student.borrow();
            if programmes.contains(&student.reg.chosen_programme) {
                students_elsewhere.insert(student.student_id.clone());
            }
        }
        rename_enrolments(
            &u.student_course_list,
            &students_elsewhere,
            old_code,
            new_code,
        );
        rename_enrolments(
            &u.student_course_history,
            &students_elsewhere,
            old_code,
            new_code,
        );

        let groups_elsewhere = self.groups_elsewhere(faculty, old_code);
        let mut group_tutors = HashSet::new();
        for e in u.tutorial_grp_course_list.iter() {
            let mut e = e.borrow_mut();
            if e.course_code == old_code && !groups_elsewhere.contains(&e.group_id) {
                e.course_code = new_code.to_string();
                if let Some(tutor_id) = &e.tutor_id {
                    group_tutors.insert(tutor_id.clone());
                }
            }
        }

        let is_elsewhere = self.is_course_elsewhere(faculty, old_code);
        let mut staying = HashSet::new();
        let added = DList::new();
        for e in u.tutor_course_list.iter() {
            let mut e = e.borrow_mut();
            if e.course_code != old_code {
                continue;
            }
            if !is_elsewhere {
                e.course_code = new_code.to_string();
                continue;
            }
            staying.insert(e.tutor_id.clone());
            if group_tutors.contains(&e.tutor_id) {
                added.add(TutorCourseAssociation::new(
                    &e.tutor_id,
                    new_code,
                    &e.tutor_type,
                ));
            }
        }
        for e in added.iter() {
            u.tutor_course_list.add(e);
        }
        staying.len()
    }
}
