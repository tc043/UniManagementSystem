//! `System.out`, and `utility.Input`: the one `Scanner` over `System.in`.
//! A [`FrontEnd`] can take the place of both.

use crate::records::Records;
use std::cell::RefCell;
use std::io::{BufRead, Write};

thread_local! {
    static OUT: RefCell<std::io::BufWriter<std::io::Stdout>> =
        RefCell::new(std::io::BufWriter::with_capacity(1 << 16, std::io::stdout()));
    static INPUT: RefCell<Scanner> = const { RefCell::new(Scanner::new()) };
    static FRONT: RefCell<Option<Box<dyn FrontEnd>>> = const { RefCell::new(None) };
}

/// What stands in for the console. It is dropped before the program prints a
/// crash or ends, so `drop` is the place to give the terminal back.
pub trait FrontEnd {
    /// The program's records, once, before the first line is read.
    fn start(&mut self, records: Records);

    /// Everything the console would show, in order.
    fn print(&mut self, text: &str);

    /// The next line without its line ending, or `None` at end of input.
    fn read_line(&mut self) -> Option<String>;
}

/// Puts `front` in place of the console.
pub fn attach(front: Box<dyn FrontEnd>) {
    FRONT.with(|f| *f.borrow_mut() = Some(front));
}

/// Gives the front end, if there is one, the program's records.
pub fn hand_over(records: Records) {
    with_front(|front| front.start(records));
}

fn with_front<T>(f: impl FnOnce(&mut dyn FrontEnd) -> T) -> Option<T> {
    FRONT.with(|front| front.borrow_mut().as_mut().map(|front| f(front.as_mut())))
}

/// `System.out.print(s)`.
pub fn print(s: &str) {
    if with_front(|front| front.print(s)).is_some() {
        return;
    }
    OUT.with(|out| {
        // A closed stdout is ignored, as PrintStream ignores write errors.
        let _ = out.borrow_mut().write_all(s.as_bytes());
    });
}

/// `System.out.println(s)`.
pub fn println(s: &str) {
    print(s);
    print("\n");
}

/// Flush `System.out` (before blocking on input, and at exit).
pub fn flush() {
    OUT.with(|out| {
        let _ = out.borrow_mut().flush();
    });
}

/// The end of all output: flushes it, and lets go of the front end.
pub fn finish() {
    flush();
    let front = FRONT.with(|f| f.borrow_mut().take());
    drop(front);
}

/// One read of the console: the next line including its terminator, or
/// `None` at end of input.
fn read_chunk() -> Option<String> {
    flush();
    let mut bytes = Vec::new();
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    match lock.read_until(b'\n', &mut bytes) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(String::from_utf8_lossy(&bytes).into_owned()),
    }
}

fn is_line_separator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}' | '\u{0085}')
}

/// `Input.nextLine()`. Ends the program when there is no input left.
pub fn next_line() -> String {
    let line = with_front(|front| front.read_line())
        .unwrap_or_else(|| INPUT.with(|input| input.borrow_mut().next_line()));
    line.unwrap_or_else(|| {
        println("\nEnd of input.");
        finish();
        std::process::exit(0);
    })
}

/// The `nextLine()` part of `java.util.Scanner`.
struct Scanner {
    buf: Vec<char>,
    pos: usize,
    closed: bool,
}

impl Scanner {
    const fn new() -> Self {
        Self {
            buf: Vec::new(),
            pos: 0,
            closed: false,
        }
    }

    fn read_more(&mut self) {
        match read_chunk() {
            Some(chunk) => {
                self.buf.drain(..self.pos);
                self.pos = 0;
                self.buf.extend(chunk.chars());
            }
            None => self.closed = true,
        }
    }

    /// The next line without its separator, or `None` at end of input.
    fn next_line(&mut self) -> Option<String> {
        loop {
            let rest = &self.buf[self.pos..];
            if let Some(i) = rest.iter().position(|&c| is_line_separator(c)) {
                let sep_len = if rest[i] == '\r' {
                    if i + 1 < rest.len() {
                        if rest[i + 1] == '\n' {
                            2
                        } else {
                            1
                        }
                    } else if self.closed {
                        1
                    } else {
                        self.read_more();
                        continue;
                    }
                } else {
                    1
                };
                let line: String = rest[..i].iter().collect();
                self.pos += i + sep_len;
                return Some(line);
            }
            if self.closed {
                if self.pos < self.buf.len() {
                    let line: String = rest.iter().collect();
                    self.pos = self.buf.len();
                    return Some(line);
                }
                return None;
            }
            self.read_more();
        }
    }
}
