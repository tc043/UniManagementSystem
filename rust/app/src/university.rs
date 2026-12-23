//! `entity.University`: everything the program knows. The subsystems share
//! its lists, and `data_file` keeps them between runs.

use std::collections::HashSet;

use crate::entity::{
    combine, r, Course, Faculty, Programme, Registrant, Student, StudentCourseAssociation, Tutor,
    TutorCourseAssociation, TutorTutorialGrpAssociation, TutorialGroup,
    TutorialGrpCourseAssociation, R,
};
use crate::java::{DList, JObj, Queue};
use crate::tgms::is_rep;

/// A clone shares the lists and the status, as a copied Java reference does.
#[derive(Clone)]
pub struct University {
    /// Whether registration is open.
    pub regis_status: R<bool>,
    pub registrant_queue: Queue<R<Registrant>>,
    pub rejected_list: DList<R<Registrant>>,
    pub student_list: DList<R<Student>>,
    pub black_list: DList<R<Student>>,
    pub removed_list: DList<R<Student>>,
    /// Who has been queued for a tutorial group, or is in one.
    pub waiting_list_history: DList<R<Student>>,
    pub tutorial_group_list: DList<R<TutorialGroup>>,
    pub faculty_list: DList<R<Faculty>>,
    /// The courses and programmes of all faculties.
    pub course_list: DList<R<Course>>,
    pub programme_list: DList<R<Programme>>,
    pub student_course_list: DList<R<StudentCourseAssociation>>,
    pub student_course_history: DList<R<StudentCourseAssociation>>,
    pub tutor_list: DList<R<Tutor>>,
    pub tutor_course_list: DList<R<TutorCourseAssociation>>,
    pub tutorial_grp_course_list: DList<R<TutorialGrpCourseAssociation>>,
    pub tutorial_grps_tutor_list: DList<R<TutorTutorialGrpAssociation>>,
}

impl University {
    /// Nothing in it, and registration open.
    pub fn new() -> Self {
        Self {
            regis_status: r(true),
            registrant_queue: Queue::new(),
            rejected_list: DList::new(),
            student_list: DList::new(),
            black_list: DList::new(),
            removed_list: DList::new(),
            waiting_list_history: DList::new(),
            tutorial_group_list: DList::new(),
            faculty_list: DList::new(),
            course_list: DList::new(),
            programme_list: DList::new(),
            student_course_list: DList::new(),
            student_course_history: DList::new(),
            tutor_list: DList::new(),
            tutor_course_list: DList::new(),
            tutorial_grp_course_list: DList::new(),
            tutorial_grps_tutor_list: DList::new(),
        }
    }

    /// `refreshCombinedLists()`: the subsystems hold on to these very lists,
    /// so they are refilled in place.
    pub fn refresh_combined_lists(&self) {
        self.course_list.clear();
        self.programme_list.clear();
        for faculty in self.faculty_list.iter() {
            let f = faculty.borrow();
            for course in f.course_list.iter() {
                self.course_list.add(course);
            }
            for programme in f.programme_list.iter() {
                self.programme_list.add(programme);
            }
        }
    }

    /// `leavePlaces(student)`: takes a student out of the tutorial group, also
    /// as its representative, and out of the waiting list. Returns whether
    /// there was a place to lose.
    pub fn leave_places(&self, student: &R<Student>) -> bool {
        let mut had_place = false;
        for group in self.tutorial_group_list.iter() {
            let students = group.borrow().enrolled_students.clone();
            if students.remove(students.position_of(student)).is_some() {
                had_place = true;
            }
            if is_rep(&group, student) {
                group.borrow_mut().group_rep = None;
                had_place = true;
            }
        }
        for programme in self.programme_list.iter() {
            let queue = programme.borrow().waiting_list_queue.clone();
            // Once around, without the student.
            for _ in 0..queue.size() {
                if let Some(first) = queue.dequeue() {
                    if first.jeq(student) {
                        had_place = true;
                    } else {
                        queue.enqueue(first);
                    }
                }
            }
        }
        // Back on the roll, the student can be queued again.
        self.waiting_list_history
            .remove(self.waiting_list_history.position_of(student));
        had_place
    }

    /// `clearPlaces()`: takes out everyone who is not on the roll. Only an
    /// older data file has such students. Returns how many lost a place.
    pub fn clear_places(&self) -> i32 {
        let mut placed = self.in_group_or_queue();
        for group in self.tutorial_group_list.iter() {
            if let Some(student) = &group.borrow().group_rep {
                placed.insert(student.borrow().student_id.clone());
            }
        }

        let mut count: i32 = 0;
        for student in combine(&self.black_list, &self.removed_list).iter() {
            // To look for each one everywhere would take long.
            let is_placed = placed.contains(&student.borrow().student_id);
            if is_placed && self.leave_places(&student) {
                count = count.wrapping_add(1);
            }
        }
        count
    }

    /// `clearHistory()`: keeps only those who are in a group or a queue in the
    /// waiting list history. An older data file can have others, whom nobody
    /// could queue again. Returns how many that were.
    pub fn clear_history(&self) -> i32 {
        let placed = self.in_group_or_queue();
        let kept = DList::new();
        for student in self.waiting_list_history.iter() {
            if placed.contains(&student.borrow().student_id) {
                kept.add(student.clone());
            }
        }
        let count = self.waiting_list_history.size().wrapping_sub(kept.size());
        self.waiting_list_history.clear();
        for student in kept.iter() {
            self.waiting_list_history.add(student);
        }
        count
    }

    fn in_group_or_queue(&self) -> HashSet<String> {
        let mut placed = HashSet::new();
        for group in self.tutorial_group_list.iter() {
            for student in group.borrow().enrolled_students.iter() {
                placed.insert(student.borrow().student_id.clone());
            }
        }
        for programme in self.programme_list.iter() {
            for student in programme.borrow().waiting_list_queue.iter() {
                placed.insert(student.borrow().student_id.clone());
            }
        }
        placed
    }
}
