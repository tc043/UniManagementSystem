//! University Management System: Rust port of the Java console application
//! in `src/` (entry point `tester.Tester`). `docs/agent/wiki/code-map.md` says
//! which Java class is where, and `rust/DECISIONS.md` why it is built this way.

mod choices;
mod code_references;
mod dao;
mod data_file;
#[cfg(test)]
mod data_file_tests;
mod entity;
mod java;
mod pcs;
mod records;
mod srms;
mod tas;
mod tgms;
mod ui;
mod university;

pub use java::io::FrontEnd;
pub use records::{Records, Saving};
pub use ui::{Choice, Kind, Question, Show};

/// Runs the program with `front` in place of the console: it gets everything
/// the program prints and gives every line the program reads.
pub fn run_with(front: Box<dyn FrontEnd>) {
    java::io::attach(front);
    run();
}

/// `tester.Tester.main` followed by `control.UniSystem.run`.
pub fn run() {
    let university = data_file::open();
    java::io::hand_over(Records::new(university.clone()));

    // control.UniSystem
    let mut srms = srms::StudentRegistrationManagementSubsystem::new(university.clone());
    let mut pcs = pcs::ProgrammeCourseSubsystem::new(university.clone());
    let mut tgms = tgms::TutorialGroupManagementSubsystem::new(university.clone());
    let mut tas = tas::TeachingAssignmentSubsystem::new(university.clone());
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
                university.refresh_combined_lists();
            }
            3 => tgms.run(),
            4 => tas.run(),
            5 => break,
            _ => {}
        }
    }
    ui::exit();
    data_file::report();
    java::io::finish();
}
