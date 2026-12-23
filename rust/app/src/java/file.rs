//! The data file on disk, and the one that is open in this session.

use crate::data_file::DataFile;
use std::cell::RefCell;
use std::fs;
use std::io::ErrorKind;

/// Name of the environment variable that names the data file.
const DATA_ENV: &str = "UMS_DATA";
/// The data file when that is not set.
const DATA_NAME: &str = "ums-data.txt";

thread_local! {
    static OPEN: RefCell<Option<DataFile>> = const { RefCell::new(None) };
}

/// The name of the data file, or `None` when nothing is to be kept.
pub fn data_name() -> Option<String> {
    let name = match std::env::var_os(DATA_ENV) {
        Some(name) => name.to_string_lossy().into_owned(),
        None => DATA_NAME.to_string(),
    };
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// What a file holds.
pub enum Contents {
    Missing,
    Unreadable,
    Bytes(Vec<u8>),
}

pub fn read(name: &str) -> Contents {
    match fs::read(name) {
        Ok(bytes) => Contents::Bytes(bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => Contents::Missing,
        Err(_) => Contents::Unreadable,
    }
}

/// Writes a new file and then gives it the name, so that a crash can't leave
/// half a file. Gives whether it worked.
pub fn write(name: &str, text: &str) -> bool {
    let new_name = format!("{name}.tmp");
    let written = fs::write(&new_name, text).and_then(|()| fs::rename(&new_name, name));
    if written.is_err() {
        // There may be none, or it can't be removed. Neither matters.
        let _ = fs::remove_file(&new_name);
    }
    written.is_ok()
}

/// Makes this the file of the session.
pub fn keep(file: DataFile) {
    OPEN.with(|open| *open.borrow_mut() = Some(file));
}

/// Does `work` on the file of the session, if there is one.
pub fn with_open(work: impl FnOnce(&mut DataFile)) {
    OPEN.with(|open| {
        if let Some(file) = open.borrow_mut().as_mut() {
            work(file);
        }
    });
}
