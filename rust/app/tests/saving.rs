//! The data file in the cases that the recorded sessions can't show: other
//! names for it, files that can't be read or written, two sessions at once,
//! links and permissions. `rust/tools/saving.py` compares more of them with
//! the Java.

mod common;

use common::{Folder, DATA};
use std::fs;
use std::io::{Read, Write};
use std::process::{Child, Command};

const TODAY: &str = "2026-12-23";
/// Into the student menus, closes the registration, and out again.
const CLOSE_REGISTRATION: &str = "1\n1\n1\n5\nY\n6\n4\n4\n5\n";
/// The same in two parts: up to the registration menu, and out again.
const TO_REGISTRATION: &str = "1\n1\n1\n";
const SWITCH: &str = "5\nY\n";
const OUT: &str = "6\n4\n4\n5\n";
const CHANGED: &str = "ums-data.txt was changed by another session. It stays as it is, and your changes are not saved.";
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

/// A session that waits for its input, so that something can happen meanwhile.
struct Session {
    child: Child,
    out: Vec<u8>,
}

impl Session {
    /// Starts it and waits until it has shown the top menu.
    fn start(command: &mut Command) -> std::io::Result<Self> {
        let child = command.spawn()?;
        let mut session = Self {
            child,
            out: Vec::new(),
        };
        session.type_in("", 1)?;
        Ok(session)
    }

    /// Types something and waits until that many more menus are there.
    fn type_in(&mut self, input: &str, menus: usize) -> std::io::Result<()> {
        if let Some(stdin) = &mut self.child.stdin {
            stdin.write_all(input.as_bytes())?;
        }
        let menus = self.text().matches("Enter your option: ").count() + menus;
        while self.text().matches("Enter your option: ").count() < menus {
            let mut some = [0; 4096];
            let n = match &mut self.child.stdout {
                Some(stdout) => stdout.read(&mut some)?,
                None => 0,
            };
            assert!(n > 0, "it ended early: {}", self.text());
            self.out.extend_from_slice(&some[..n]);
        }
        Ok(())
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).into_owned()
    }

    /// Types the rest and gives all that the session printed.
    fn end(mut self, input: &str) -> std::io::Result<String> {
        if let Some(mut stdin) = self.child.stdin.take() {
            stdin.write_all(input.as_bytes())?;
        }
        if let Some(mut stdout) = self.child.stdout.take() {
            stdout.read_to_end(&mut self.out)?;
        }
        assert!(self.child.wait()?.success(), "{}", self.text());
        Ok(self.text())
    }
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
    let mut session = Session::start(program.env("UMS_DATA", "new/data.txt")).unwrap();
    session.type_in(TO_REGISTRATION, 3).unwrap();
    session.type_in(SWITCH, 1).unwrap();
    fs::create_dir(folder.path("new")).unwrap();
    let out = session.end(OUT).unwrap();
    let failed = message("Could not save to new/data.txt.");
    assert_eq!(out.matches(&failed).count(), 1, "{out}");
    let saved = message("Your changes are saved in new/data.txt.");
    assert!(out.ends_with(&saved), "{out}");
    assert!(folder.path("new").join("data.txt").is_file());
}

#[test]
fn nothing_is_unsaved_once_the_change_is_undone() {
    let folder = Folder::new().unwrap();
    let mut program = folder.program(TODAY);
    let program = program.env("UMS_DATA", "missing/data.txt");
    let input = [TO_REGISTRATION, SWITCH, SWITCH, OUT].concat();
    let (status, out) = run(program, &input).unwrap();
    assert_eq!(status, Some(0));
    let failed = message("Could not save to missing/data.txt.");
    assert_eq!(out.matches(&failed).count(), 1, "{out}");
    assert!(out.ends_with(EXIT), "{out}");
}

/// Two sessions start without a file, or on the same one.
#[test]
fn what_another_session_saved_stays() {
    for has_file in [false, true] {
        let folder = Folder::new().unwrap();
        if has_file {
            run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
        }
        let mut session = Session::start(&mut folder.program(TODAY)).unwrap();
        session.type_in(TO_REGISTRATION, 3).unwrap();
        // Closes or opens the registration and takes in a registrant.
        let add = "1\nANN LEE\na@b.c\nRDS\nF\n3\nY\nY\n";
        let input = [
            TO_REGISTRATION,
            if has_file { SWITCH } else { "" },
            add,
            OUT,
        ]
        .concat();
        run(&mut folder.program(TODAY), &input).unwrap();
        let other = fs::read_to_string(folder.path(DATA)).unwrap();
        assert!(other.contains("ANN LEE"), "{other}");

        session.type_in(SWITCH, 1).unwrap();
        session.type_in(SWITCH, 1).unwrap();
        session.type_in(SWITCH, 1).unwrap();
        let out = session.end(OUT).unwrap();
        assert_eq!(out.matches(&message(CHANGED)).count(), 1, "{out}");
        let end = message("Your changes are not saved.");
        assert!(out.ends_with(&format!("{EXIT}{end}")), "{out}");
        assert_eq!(fs::read_to_string(folder.path(DATA)).unwrap(), other);
        assert_eq!(folder.names().unwrap(), [DATA]);
    }
}

#[test]
fn saving_goes_on_once_the_file_is_put_back() {
    let folder = Folder::new().unwrap();
    run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    let first = fs::read(folder.path(DATA)).unwrap();
    let mut session = Session::start(&mut folder.program(TODAY)).unwrap();
    session.type_in(TO_REGISTRATION, 3).unwrap();
    fs::write(folder.path(DATA), "something else").unwrap();
    session.type_in(SWITCH, 1).unwrap();
    assert!(session.text().contains(CHANGED), "{}", session.text());
    fs::write(folder.path(DATA), &first).unwrap();
    let out = session.end(OUT).unwrap();
    let saved = message("Your changes are saved in ums-data.txt.");
    assert!(out.ends_with(&saved), "{out}");
    assert_ne!(fs::read(folder.path(DATA)).unwrap(), first);
}

#[test]
fn a_file_that_is_gone_is_written_again() {
    let folder = Folder::new().unwrap();
    run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    let session = Session::start(&mut folder.program(TODAY)).unwrap();
    fs::remove_file(folder.path(DATA)).unwrap();
    let out = session.end(CLOSE_REGISTRATION).unwrap();
    let saved = message("Your changes are saved in ums-data.txt.");
    assert!(out.ends_with(&saved), "{out}");
    assert_eq!(folder.names().unwrap(), [DATA]);
}

#[test]
fn the_same_change_in_two_sessions_is_saved() {
    let folder = Folder::new().unwrap();
    let session = Session::start(&mut folder.program(TODAY)).unwrap();
    run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
    let first = fs::read(folder.path(DATA)).unwrap();
    let out = session.end(CLOSE_REGISTRATION).unwrap();
    let saved = message("Your changes are saved in ums-data.txt.");
    assert!(out.ends_with(&format!("{EXIT}{saved}")), "{out}");
    assert_eq!(fs::read(folder.path(DATA)).unwrap(), first);
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};

    fn mode(folder: &Folder, name: &str) -> std::io::Result<u32> {
        Ok(fs::metadata(folder.path(name))?.permissions().mode() & 0o777)
    }

    fn set_mode(folder: &Folder, name: &str, mode: u32) -> std::io::Result<()> {
        fs::set_permissions(folder.path(name), fs::Permissions::from_mode(mode))
    }

    #[test]
    fn a_link_and_the_permissions_stay() {
        let folder = Folder::new().unwrap();
        run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
        fs::create_dir(folder.path("real")).unwrap();
        fs::rename(folder.path(DATA), folder.path("real/file")).unwrap();
        symlink("real/file", folder.path(DATA)).unwrap();
        let before = fs::read(folder.path("real/file")).unwrap();
        for bits in [0o600, 0o666] {
            set_mode(&folder, "real/file", bits).unwrap();
            let (_, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
            let saved = message("Your changes are saved in ums-data.txt.");
            assert!(out.ends_with(&saved), "{out}");
            let target = fs::read_link(folder.path(DATA)).unwrap();
            assert_eq!(target.to_str(), Some("real/file"));
            assert_eq!(mode(&folder, "real/file").unwrap(), bits);
        }
        // Closed, opened and closed again.
        assert_eq!(fs::read(folder.path("real/file")).unwrap(), before);
        assert_eq!(folder.names().unwrap(), ["real", DATA]);
        assert_eq!(fs::read_dir(folder.path("real")).unwrap().count(), 1);
    }

    #[test]
    fn a_write_protected_file_stays() {
        let folder = Folder::new().unwrap();
        run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
        let before = fs::read(folder.path(DATA)).unwrap();
        set_mode(&folder, DATA, 0o444).unwrap();
        let open = fs::OpenOptions::new().write(true).open(folder.path(DATA));
        if open.is_ok() {
            // Root may write to any file.
            return;
        }
        let (_, out) = run(&mut folder.program(TODAY), CLOSE_REGISTRATION).unwrap();
        assert!(
            out.contains(&message("Could not save to ums-data.txt.")),
            "{out}"
        );
        assert!(
            out.ends_with(&message("Your changes are not saved.")),
            "{out}"
        );
        assert_eq!(fs::read(folder.path(DATA)).unwrap(), before);
        assert_eq!(mode(&folder, DATA).unwrap(), 0o444);
        assert_eq!(folder.names().unwrap(), [DATA]);
    }
}
