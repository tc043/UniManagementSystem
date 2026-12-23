//! What a [`FrontEnd`](crate::FrontEnd) can look up while the program waits
//! for a line, to offer a choice where the console wants an ID typed. The
//! lists are the program's own, so what it changes shows here. Java has no
//! counterpart, and the console does not use this.

use crate::entity::{Faculty, Student, Tutor, TutorialGroup, R};
use crate::java::DList;

/// One record: the ID the program takes, and words to tell it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    pub label: String,
}

impl Record {
    fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
        }
    }
}

/// The lists behind the IDs.
pub struct Records {
    pub(crate) student_list: DList<R<Student>>,
    pub(crate) black_list: DList<R<Student>>,
    pub(crate) faculty_list: DList<R<Faculty>>,
    pub(crate) tutorial_group_list: DList<R<TutorialGroup>>,
    pub(crate) tutor_list: DList<R<Tutor>>,
}

impl Records {
    pub fn students(&self) -> Vec<Record> {
        students(&self.student_list)
    }

    pub fn blacklisted(&self) -> Vec<Record> {
        students(&self.black_list)
    }

    /// The programmes of every faculty.
    pub fn programmes(&self) -> Vec<Record> {
        let mut found = Vec::new();
        for faculty in self.faculty_list.iter() {
            let list = faculty.borrow().programme_list.clone();
            for p in list.iter() {
                let p = p.borrow();
                found.push(Record::new(&p.programme_id, &p.programme_name));
            }
        }
        found
    }

    /// The courses of every faculty.
    pub fn courses(&self) -> Vec<Record> {
        let mut found = Vec::new();
        for faculty in self.faculty_list.iter() {
            let list = faculty.borrow().course_list.clone();
            for c in list.iter() {
                let c = c.borrow();
                found.push(Record::new(&c.course_code, &c.course_name));
            }
        }
        found
    }

    pub fn groups(&self) -> Vec<Record> {
        let mut found = Vec::new();
        for g in self.tutorial_group_list.iter() {
            let g = g.borrow();
            let label = format!(
                "{}, {} of {} students",
                g.programme_id,
                g.enrolled_students.size(),
                g.capacity
            );
            found.push(Record::new(&g.group_id, &label));
        }
        found
    }

    pub fn tutors(&self) -> Vec<Record> {
        let mut found = Vec::new();
        for t in self.tutor_list.iter() {
            let t = t.borrow();
            found.push(Record::new(&t.tutor_id, &t.tutor_name));
        }
        found
    }

    /// The tutors' education levels, each once.
    pub fn education_levels(&self) -> Vec<String> {
        let mut found = Vec::new();
        for t in self.tutor_list.iter() {
            let level = t.borrow().education_level.clone();
            if !found.contains(&level) {
                found.push(level);
            }
        }
        found
    }
}

fn students(list: &DList<R<Student>>) -> Vec<Record> {
    let mut found = Vec::new();
    for s in list.iter() {
        let s = s.borrow();
        let label = format!("{}, {}", s.reg.name, s.reg.chosen_programme);
        found.push(Record::new(&s.student_id, &label));
    }
    found
}
