//! What the tests that run the program share.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The data file when `UMS_DATA` is not set.
pub const DATA: &str = "ums-data.txt";

/// An empty folder to run the program in. It is removed when this is dropped.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> std::io::Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ums-test-{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(name);
        // One may be left from an earlier process with the same number.
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The names of what is in the folder.
    pub fn names(&self) -> std::io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.0)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    /// The program, ready to start in this folder.
    pub fn program(&self, today: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_uni-management-system"));
        command
            .current_dir(&self.0)
            .env("UMS_TODAY", today)
            .env_remove("UMS_DATA")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
