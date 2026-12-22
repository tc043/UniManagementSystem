//! Emulation of the parts of the Java runtime the original program leans on.
//!
//! The port keeps the original's observable behaviour, bugs included, so the
//! pieces of `java.lang`, `java.util` and `java.time` whose output reaches the
//! console are reproduced here rather than replaced with Rust idioms.

pub mod date;
pub mod io;
pub mod list;
pub mod num;
#[cfg(test)]
mod oracle;
pub mod text;

pub use date::LocalDate;
pub use io::{next_line, print, println};
pub use list::{AList, DList, JObj, Queue};

/// Ends the program the way an uncaught Java exception ends `main`:
/// flush stdout, print `Exception in thread "main" <exception>` to stderr,
/// exit with status 1.
pub fn crash(exception: &str) -> ! {
    io::flush();
    eprintln!("Exception in thread \"main\" {exception}");
    std::process::exit(1);
}

/// A `NullPointerException` with the JDK's helpful message.
pub fn npe(message: &str) -> ! {
    crash(&format!("java.lang.NullPointerException: {message}"))
}
