//! The data file on disk, and the one that is open in this session.

use crate::data_file::DataFile;
use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;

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
/// half a file. A link stays, and so do the permissions of a file that is
/// there. Gives whether it worked.
pub fn write(name: &str, text: &str) -> bool {
    let Ok((path, permissions)) = place(name) else {
        return false;
    };
    let mut new_path = path.clone().into_os_string();
    new_path.push(".tmp");
    let written =
        write_new(&new_path, permissions, text).and_then(|()| fs::rename(&new_path, &path));
    if written.is_err() {
        // There may be none, or it can't be removed. Neither matters.
        let _ = fs::remove_file(&new_path);
    }
    written.is_ok()
}

/// Where the text has to go: the file that a link leads to, with its
/// permissions, or the name itself when there is no file.
fn place(name: &str) -> io::Result<(PathBuf, Option<Permissions>)> {
    match fs::canonicalize(name) {
        Ok(path) => {
            // Renaming would get past a write protection, so look for one.
            OpenOptions::new().write(true).open(&path)?;
            let permissions = fs::metadata(&path)?.permissions();
            Ok((path, Some(permissions)))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok((PathBuf::from(name), None)),
        Err(e) => Err(e),
    }
}

/// Sets the permissions before there is anything to read.
fn write_new(path: &OsString, permissions: Option<Permissions>, text: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    if let Some(permissions) = permissions {
        fs::set_permissions(path, permissions)?;
    }
    file.write_all(text.as_bytes())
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
