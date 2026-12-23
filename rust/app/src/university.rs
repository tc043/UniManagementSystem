//! `entity.University`: everything the program knows. The subsystems share
//! its lists, and `data_file` keeps them between runs.

use crate::entity::{
    r, Course, Faculty, Programme, ProgrammeCourseAssociation, Registrant, Student,
    StudentCourseAssociation, Tutor, TutorCourseAssociation, TutorTutorialGrpAssociation,
    TutorialGroup, TutorialGrpCourseAssociation, R,
};
use crate::java::{DList, Queue};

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
    /// The courses, programmes and links of all faculties.
    pub course_list: DList<R<Course>>,
    pub programme_list: DList<R<Programme>>,
    pub programme_course_list: DList<R<ProgrammeCourseAssociation>>,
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
            programme_course_list: DList::new(),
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
        self.programme_course_list.clear();
        for faculty in self.faculty_list.iter() {
            let f = faculty.borrow();
            for course in f.course_list.iter() {
                self.course_list.add(course);
            }
            for programme in f.programme_list.iter() {
                self.programme_list.add(programme);
            }
            for association in f.programme_course_list.iter() {
                self.programme_course_list.add(association);
            }
        }
    }
}
