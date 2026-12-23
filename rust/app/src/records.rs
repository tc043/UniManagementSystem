//! What a [`FrontEnd`](crate::FrontEnd) can tell about the program's records.
//! The lists are the program's own, so what it changes shows here. Java has no
//! counterpart, and the console does not use this.

use crate::java::file;
use crate::university::University;

/// What becomes of the user's changes. The program saves them each time it
/// shows a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saving {
    /// There is no data file.
    Off,
    Works,
    /// The last try failed.
    Fails,
}

/// For `io::ask` only. A message can come in the middle of a save, when the
/// file is in use, and then this would panic. A question can't.
pub(crate) fn saving() -> Saving {
    let mut saving = Saving::Off;
    file::with_open(|file| {
        saving = if file.has_failed {
            Saving::Fails
        } else {
            Saving::Works
        };
    });
    saving
}

pub struct Records {
    university: University,
}

impl Records {
    pub(crate) fn new(university: University) -> Self {
        Self { university }
    }

    /// How many there are of each.
    pub fn counts(&self) -> [(&'static str, i32); 6] {
        let u = &self.university;
        // The combined lists are behind while the faculty menus are open.
        let mut programmes = 0;
        let mut courses = 0;
        for faculty in u.faculty_list.iter() {
            let faculty = faculty.borrow();
            programmes += faculty.programme_list.size();
            courses += faculty.course_list.size();
        }
        [
            ("Students", u.student_list.size()),
            ("On the blacklist", u.black_list.size()),
            ("Programmes", programmes),
            ("Courses", courses),
            ("Tutorial groups", u.tutorial_group_list.size()),
            ("Tutors", u.tutor_list.size()),
        ]
    }
}
