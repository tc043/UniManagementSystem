//! University Management System: Rust port of the Java console application
//! in `src/` (entry point `tester.Tester`). See `rust/MAP.md` for the
//! file-by-file mapping and `rust/DECISIONS.md` for why it is built this way.

mod code_references;
mod dao;
mod entity;
mod java;
mod pcs;
mod records;
mod srms;
mod tas;
mod tgms;
mod ui;

use code_references::CodeReferences;
use entity::R;
use java::DList;

pub use java::io::FrontEnd;
pub use records::{Record, Records};

/// Runs the program with `front` in place of the console: it gets everything
/// the program prints and gives every line the program reads.
pub fn run_with(front: Box<dyn FrontEnd>) {
    java::io::attach(front);
    run();
}

/// `tester.Tester.main` followed by `control.UniSystem.run`.
pub fn run() {
    let registrant_queue = dao::initialize_registrant();
    let student_list = dao::initialize_student(&registrant_queue);
    let rejected_list: DList<R<entity::Registrant>> = DList::new();
    let black_list: DList<R<entity::Student>> = DList::new();
    let removed_list: DList<R<entity::Student>> = DList::new();
    let student_course_list = dao::initialize_student_course();
    let student_course_history = DList::new();
    let faculty_list = dao::initialize_faculty();
    let mut course_list = DList::new();
    let mut programme_list = DList::new();
    let mut programme_course_list = DList::new();
    for e in faculty_list.iter() {
        let f = e.borrow();
        course_list = DList::combine(&course_list, &f.course_list);
        programme_list = DList::combine(&programme_list, &f.programme_list);
        programme_course_list = DList::combine(&programme_course_list, &f.programme_course_list);
    }
    let tutorial_group_list = dao::initialize_tut_group(&programme_list, &student_list);
    let waiting_list_history: DList<R<entity::Student>> = DList::new();
    // The seeded group members are placed already, so they cannot be queued again.
    for group in tutorial_group_list.iter() {
        for student in group.borrow().enrolled_students.iter() {
            waiting_list_history.add(student);
        }
    }
    let tutor_list = dao::initialize_tutor();
    let tutor_course_list = dao::initialize_tutor_course();
    let tutorial_grp_course_list = dao::initialize_tut_grp_course();
    let tutorial_grps_tutor_list = dao::initialize_tutor_tut_group();

    java::io::hand_over(Records {
        student_list: student_list.clone(),
        black_list: black_list.clone(),
        faculty_list: faculty_list.clone(),
        tutorial_group_list: tutorial_group_list.clone(),
        tutor_list: tutor_list.clone(),
    });

    // control.UniSystem
    let references = CodeReferences {
        registrant_queue: registrant_queue.clone(),
        rejected_list: rejected_list.clone(),
        student_list: student_list.clone(),
        black_list: black_list.clone(),
        removed_list: removed_list.clone(),
        tutorial_group_list: tutorial_group_list.clone(),
        student_course_list: student_course_list.clone(),
        tutor_course_list: tutor_course_list.clone(),
        tutorial_grp_course_list: tutorial_grp_course_list.clone(),
    };
    let mut srms = srms::StudentRegistrationManagementSubsystem::new(srms::SrmsData {
        registrant_queue,
        student_list: student_list.clone(),
        course_list: course_list.clone(),
        rejected_list,
        black_list,
        removed_list,
        student_course_list,
        student_course_history,
        programme_course_list: programme_course_list.clone(),
        programme_list: programme_list.clone(),
    });
    let mut pcs = pcs::ProgrammeCourseSubsystem::new(faculty_list.clone(), references);
    let mut tgms = tgms::TutorialGroupManagementSubsystem::new(
        student_list,
        tutorial_group_list.clone(),
        programme_list.clone(),
        waiting_list_history,
    );
    let mut tas = tas::TeachingAssignmentSubsystem::new(tas::TasData {
        tutor_list,
        tutor_course_list,
        tutorial_grp_course_list,
        tutorial_grps_tutor_list,
        tutorial_group_list,
        course_list: course_list.clone(),
    });
    let menu = ui::Menu::of(
        "University Management System",
        &[
            "Student Registration Management Subsystem",
            "Course Management Subsystem",
            "Tutorial Group Management Subsystem",
            "Teaching Assignment Subsystem",
            "Exit",
        ],
    );
    loop {
        match menu.display_and_get_choice() {
            1 => srms.run(),
            2 => {
                pcs.run();
                // `refreshCombinedLists`: the other subsystems hold on to
                // these very lists, so they are refilled in place.
                course_list.clear();
                programme_list.clear();
                programme_course_list.clear();
                for faculty in faculty_list.iter() {
                    let f = faculty.borrow();
                    for course in f.course_list.iter() {
                        course_list.add(course);
                    }
                    for programme in f.programme_list.iter() {
                        programme_list.add(programme);
                    }
                    for association in f.programme_course_list.iter() {
                        programme_course_list.add(association);
                    }
                }
            }
            3 => tgms.run(),
            4 => tas.run(),
            5 => break,
            _ => {}
        }
    }
    ui::exit();
    java::io::finish();
}
