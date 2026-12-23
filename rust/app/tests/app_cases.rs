//! Replays every recorded case in `rust/app-cases/` against the Rust binary.
//!
//! A case is `NAME.in` (stdin), `NAME.out` (expected stdout), `NAME.exit`
//! (exit code, then the first stderr line) and `NAME.today` (the date of the
//! session, given to the program as `UMS_TODAY`). `NAME.data`, if there is
//! one, is the data file before the session, and `NAME.saved` is the one
//! after it; without a `.saved` there must be none. The recordings come from
//! the original Java program via `rust/tools/record.py`; when a case fails,
//! fix the port, never the recording.

mod common;

use common::{Folder, DATA};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../app-cases")
}

fn first_difference(expected: &str, actual: &str) -> String {
    for (i, (e, a)) in expected.lines().zip(actual.lines()).enumerate() {
        if e != a {
            return format!("line {}:\n  expected: {e:?}\n  actual:   {a:?}", i + 1);
        }
    }
    format!(
        "one output is a prefix of the other ({} vs {} lines)",
        expected.lines().count(),
        actual.lines().count()
    )
}

fn run_case(input: &Path) -> Result<(), String> {
    let name = input.with_extension("");
    let read = |ext: &str| {
        fs::read_to_string(name.with_extension(ext)).map_err(|e| format!("cannot read .{ext}: {e}"))
    };
    let expected_out = read("out")?;
    let exit = read("exit")?;
    let today = read("today")?;
    let mut exit_lines = exit.lines();
    let expected_code: i32 = exit_lines
        .next()
        .and_then(|l| l.trim().parse().ok())
        .ok_or("bad .exit file")?;
    let expected_err = exit_lines.next().unwrap_or("").to_string();

    let folder = Folder::new().map_err(|e| format!("make a folder: {e}"))?;
    let data = name.with_extension("data");
    if data.exists() {
        fs::copy(&data, folder.path(DATA)).map_err(|e| format!("copy .data: {e}"))?;
    }
    let saved = name.with_extension("saved");
    let expected_saved = if saved.exists() {
        Some(fs::read(&saved).map_err(|e| format!("read .saved: {e}"))?)
    } else {
        None
    };

    let mut child = folder
        .program(today.trim())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let stdin_bytes = fs::read(input).map_err(|e| format!("read .in: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        // The program may exit before reading everything; that is fine.
        let _ = stdin.write_all(&stdin_bytes);
    }
    let output = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let actual_out = String::from_utf8_lossy(&output.stdout);
    let actual_err = String::from_utf8_lossy(&output.stderr);
    let actual_err = actual_err.lines().next().unwrap_or("");
    let actual_code = output.status.code().unwrap_or(-1);

    let mut problems = Vec::new();
    if actual_out != expected_out {
        problems.push(format!(
            "stdout differs at {}",
            first_difference(&expected_out, &actual_out)
        ));
    }
    if actual_code != expected_code {
        problems.push(format!("exit code {actual_code}, expected {expected_code}"));
    }
    if actual_err != expected_err {
        problems.push(format!("stderr {actual_err:?}, expected {expected_err:?}"));
    }
    problems.extend(compare_saved(&folder, expected_saved.as_deref())?);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// The data file after the session, and that there is nothing else.
fn compare_saved(folder: &Folder, expected: Option<&[u8]>) -> Result<Option<String>, String> {
    let names = folder
        .names()
        .map_err(|e| format!("list the folder: {e}"))?;
    let expected_names: &[&str] = if expected.is_some() { &[DATA] } else { &[] };
    if names != expected_names {
        return Ok(Some(format!(
            "the folder has {names:?}, expected {expected_names:?}"
        )));
    }
    let Some(expected) = expected else {
        return Ok(None);
    };
    let actual = fs::read(folder.path(DATA)).map_err(|e| format!("read the data file: {e}"))?;
    if actual == expected {
        return Ok(None);
    }
    let expected = String::from_utf8_lossy(expected);
    let actual = String::from_utf8_lossy(&actual);
    Ok(Some(format!(
        "the data file differs at {}",
        first_difference(&expected, &actual)
    )))
}

#[test]
fn recorded_cases_match_the_java_original() {
    let filter = std::env::var("UMS_CASE").ok();
    let mut inputs: Vec<PathBuf> = fs::read_dir(cases_dir())
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    inputs.retain(|p| p.extension().is_some_and(|e| e == "in"));
    if let Some(f) = &filter {
        inputs.retain(|p| {
            p.file_stem()
                .is_some_and(|s| s.to_string_lossy().contains(f.as_str()))
        });
    }
    inputs.sort();
    assert!(!inputs.is_empty(), "no cases found in {:?}", cases_dir());

    let mut failures = Vec::new();
    for input in &inputs {
        if let Err(problem) = run_case(input) {
            let stem = input.file_stem().map(|s| s.to_string_lossy().into_owned());
            failures.push(format!("--- {}\n{problem}", stem.unwrap_or_default()));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases failed:\n{}",
        failures.len(),
        inputs.len(),
        failures.join("\n")
    );
}
