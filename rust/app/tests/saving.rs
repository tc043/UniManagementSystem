//! The data file in the cases that the recorded sessions can't show: other
//! names for it, and files that can't be read or written.

mod common;

use common::{Folder, DATA};
use std::fs;
use std::io::{Read, Write};
use std::process::Command;

const TODAY: &str = "2026-12-23";
/// Into the student menus, closes the registration, and out again.
const CLOSE_REGISTRATION: &str = "1\n1\n1\n5\nY\n6\n4\n4\n5\n";
const EXIT: &str = "\u{1b}[34mMessage: Exit...\n\u{1b}[0m";

fn message(text: &str) -> String {
    format!("\u{1b}[34mMessage: {text}\u{1b}[0m\n")
}

/// Runs the program to its end. Gives its exit status and stdout.
fn run(command: &mut Command, input: &str) -> std::io::Result<(Option<i32>, String)> {
    let mut child = command.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // The program may end before it reads anything.
        let _ = stdin.write_all(input.as_bytes());
    }
    let output = child.wait_with_output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.code(), stdout))
}

#[test]
fn a_session_goes_on_where_the_last_one_ended() {
    let folder = Folder::new().unwrap();
    let (status, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    let saved = message("Your changes are saved in ums-data.txt.");
    assert_eq!(status, Some(0));
    assert!(out.ends_with(&format!("{EXIT}{saved}")), "{out}");
    assert!(!out.contains("Loaded"), "{out}");
    assert_eq!(folder.names().unwrap(), [DATA]);
    let first = fs::read_to_string(folder.path(DATA)).unwrap();
    assert!(first.contains("\nregistration\tclosed\n"), "{first}");

    let (status, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    let loaded = message("Loaded the data in ums-data.txt.");
    assert_eq!(status, Some(0));
    assert!(out.starts_with(&loaded), "{out}");
    let second = fs::read_to_string(folder.path(DATA)).unwrap();
    let opened = first.replace("\nregistration\tclosed\n", "\nregistration\topen\n");
    assert_eq!(second, opened);
}

#[test]
fn a_session_without_changes_writes_nothing() {
    let folder = Folder::new().unwrap();
    let (status, out) = run(&mut folder.program(TODAY), "5\n").unwrap();
    assert_eq!(status, Some(0));
    assert!(out.ends_with(EXIT), "{out}");
    assert!(folder.names().unwrap().is_empty());
}

#[test]
fn an_empty_name_keeps_nothing() {
    let folder = Folder::new().unwrap();
    fs::write(folder.path(DATA), "not read").unwrap();
    let mut program = folder.program(TODAY);
    let (status, out) = run(program.env("UMS_DATA", ""), CLOSE_REGISTRATION).unwrap();
    assert_eq!(status, Some(0));
    assert!(out.ends_with(EXIT), "{out}");
    assert_eq!(folder.names().unwrap(), [DATA]);
    assert_eq!(fs::read(folder.path(DATA)).unwrap(), b"not read");
}

#[test]
fn the_file_can_have_another_name() {
    let folder = Folder::new().unwrap();
    let path = folder.path("Uni data é.txt");
    let name = path.to_str().unwrap();
    let mut program = folder.program(TODAY);
    let (_, out) = run(program.env("UMS_DATA", name), CLOSE_REGISTRATION).unwrap();
    let saved = message(&format!("Your changes are saved in {name}."));
    assert!(out.ends_with(&saved), "{out}");
    assert_eq!(folder.names().unwrap().len(), 1);
    assert!(path.is_file());
}

#[test]
fn a_file_that_cannot_be_read_ends_the_program() {
    let folder = Folder::new().unwrap();
    fs::create_dir(folder.path(DATA)).unwrap();
    let (status, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    assert_eq!(status, Some(1));
    let expected = "ums-data.txt could not be read. Move it away to start with the sample data.";
    assert_eq!(out, message(expected));
    assert_eq!(folder.names().unwrap(), [DATA]);
}

#[test]
fn a_damaged_file_ends_the_program_and_stays() {
    let folder = Folder::new().unwrap();
    let damaged = "university\t1\ncounters\t1\t2\n";
    fs::write(folder.path(DATA), damaged).unwrap();
    let (status, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    assert_eq!(status, Some(1));
    let expected = "Line 2 of ums-data.txt is damaged. Repair it, or move the file away to start with the sample data.";
    assert_eq!(out, message(expected));
    assert_eq!(fs::read_to_string(folder.path(DATA)).unwrap(), damaged);
    assert_eq!(folder.names().unwrap(), [DATA]);
}

#[test]
fn a_file_that_cannot_be_written_is_told_once() {
    let folder = Folder::new().unwrap();
    let mut program = folder.program(TODAY);
    let program = program.env("UMS_DATA", "missing/data.txt");
    let (status, out) = run(program, CLOSE_REGISTRATION).unwrap();
    assert_eq!(status, Some(0));
    let failed = message("Could not save to missing/data.txt.");
    assert_eq!(out.matches(&failed).count(), 1, "{out}");
    let end = message("Your changes are not saved.");
    assert!(out.ends_with(&format!("{EXIT}{end}")), "{out}");
    assert!(folder.names().unwrap().is_empty());
}

/// The program goes on trying at each menu.
#[test]
fn a_later_try_to_save_can_work() {
    let folder = Folder::new().unwrap();
    let mut program = folder.program(TODAY);
    let mut child = program.env("UMS_DATA", "new/data.txt").spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    // The top menu, two more, the registration menu, and that one again.
    stdin.write_all(b"1\n1\n1\n5\nY\n").unwrap();
    let mut out = Vec::new();
    while String::from_utf8_lossy(&out)
        .matches("Enter your option: ")
        .count()
        < 5
    {
        let mut some = [0; 4096];
        let n = stdout.read(&mut some).unwrap();
        assert!(n > 0, "it ended early: {}", String::from_utf8_lossy(&out));
        out.extend_from_slice(&some[..n]);
    }
    fs::create_dir(folder.path("new")).unwrap();
    stdin.write_all(b"6\n4\n4\n5\n").unwrap();
    drop(stdin);
    stdout.read_to_end(&mut out).unwrap();
    assert!(child.wait().unwrap().success());
    let out = String::from_utf8(out).unwrap();
    let failed = message("Could not save to new/data.txt.");
    assert_eq!(out.matches(&failed).count(), 1, "{out}");
    let saved = message("Your changes are saved in new/data.txt.");
    assert!(out.ends_with(&saved), "{out}");
    assert!(folder.path("new").join("data.txt").is_file());
}
