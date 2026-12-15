//! `System.out` and `java.util.Scanner(System.in)`.
//!
//! Java code here creates many `Scanner` objects over the same `System.in`.
//! Each one owns a private buffer, and whatever one scanner has buffered but
//! not consumed is lost when that scanner is dropped. Typed interactively,
//! every read of the console returns exactly one line, so the port models
//! "one underlying read = one line" and gives each [`Scanner`] its own
//! buffer, created and dropped where the Java code creates and drops its
//! scanners.

use std::cell::RefCell;
use std::io::{BufRead, Write};

thread_local! {
    static OUT: RefCell<std::io::BufWriter<std::io::Stdout>> =
        RefCell::new(std::io::BufWriter::with_capacity(1 << 16, std::io::stdout()));
}

/// `System.out.print(s)`.
pub fn print(s: &str) {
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

/// `Character.isWhitespace`, the default `Scanner` delimiter class.
fn is_java_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | '\u{001C}'..='\u{001F}'
            | ' '
            | '\u{1680}'
            | '\u{2000}'..='\u{2006}'
            | '\u{2008}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

fn is_line_separator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}' | '\u{0085}')
}

/// `new Scanner(System.in)`.
pub struct Scanner {
    buf: Vec<char>,
    pos: usize,
    closed: bool,
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

impl Scanner {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            pos: 0,
            closed: false,
        }
    }

    fn read_more(&mut self) {
        match read_chunk() {
            Some(chunk) => self.buf.extend(chunk.chars()),
            None => self.closed = true,
        }
    }

    /// `nextLine()`.
    pub fn next_line(&mut self) -> String {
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
                return line;
            }
            if self.closed {
                if self.pos < self.buf.len() {
                    let line: String = rest.iter().collect();
                    self.pos = self.buf.len();
                    return line;
                }
                super::crash("java.util.NoSuchElementException: No line found");
            }
            self.read_more();
        }
    }

    /// Finds the next complete token, reading input as needed. Returns its
    /// `(start, end)` in the buffer without consuming it, or `None` at end
    /// of input.
    fn peek_token(&mut self) -> Option<(usize, usize)> {
        loop {
            let mut start = self.pos;
            while start < self.buf.len() && is_java_whitespace(self.buf[start]) {
                start += 1;
            }
            if start < self.buf.len() {
                let mut end = start;
                while end < self.buf.len() && !is_java_whitespace(self.buf[end]) {
                    end += 1;
                }
                if end < self.buf.len() || self.closed {
                    return Some((start, end));
                }
            } else if self.closed {
                return None;
            }
            self.read_more();
        }
    }

    fn token_text(&self, (start, end): (usize, usize)) -> String {
        self.buf[start..end].iter().collect()
    }

    /// `next()`.
    pub fn next(&mut self) -> String {
        match self.peek_token() {
            Some(span) => {
                self.pos = span.1;
                self.token_text(span)
            }
            None => super::crash("java.util.NoSuchElementException"),
        }
    }

    /// `hasNextInt()`.
    pub fn has_next_int(&mut self) -> bool {
        match self.peek_token() {
            Some(span) => matches!(scan_int(&self.token_text(span)), IntScan::Value(_)),
            None => false,
        }
    }

    /// `nextInt()`.
    pub fn next_int(&mut self) -> i32 {
        let Some(span) = self.peek_token() else {
            super::crash("java.util.NoSuchElementException");
        };
        let token = self.token_text(span);
        match scan_int(&token) {
            IntScan::NoMatch => super::crash("java.util.InputMismatchException"),
            IntScan::Overflow(processed) => super::crash(&format!(
                "java.util.InputMismatchException: For input string: \"{processed}\""
            )),
            IntScan::Value(v) => {
                self.pos = span.1;
                v
            }
        }
    }

    /// `hasNextDouble()`.
    pub fn has_next_double(&mut self) -> bool {
        match self.peek_token() {
            Some(span) => matches!(scan_double(&self.token_text(span)), DoubleScan::Value(_)),
            None => false,
        }
    }

    /// `nextDouble()`.
    pub fn next_double(&mut self) -> f64 {
        let Some(span) = self.peek_token() else {
            super::crash("java.util.NoSuchElementException");
        };
        match scan_double(&self.token_text(span)) {
            DoubleScan::Value(v) => {
                self.pos = span.1;
                v
            }
            DoubleScan::NoMatch => super::crash("java.util.InputMismatchException"),
            DoubleScan::Unparsable(message) => {
                super::crash(&format!("java.util.InputMismatchException: {message}"))
            }
        }
    }
}

#[derive(PartialEq, Debug)]
pub(crate) enum IntScan {
    Value(i32),
    NoMatch,
    /// Matches the pattern but `Integer.parseInt` rejects it; carries the
    /// processed token for the exception message.
    Overflow(String),
}

#[derive(PartialEq, Debug)]
pub(crate) enum DoubleScan {
    Value(f64),
    NoMatch,
    /// Matches the pattern but `Double.parseDouble` rejects it; carries the
    /// `NumberFormatException` message.
    Unparsable(String),
}

/// `\p{javaDigit}`: any Unicode decimal digit, any plane.
fn is_digit(c: char) -> bool {
    super::num::java_digit(c).is_some()
}

/// Scanner's `en_US` numeral: `digit++ | [digit&&[^0]] digit? digit? (, digit digit digit)+`.
fn matches_numeral(s: &[char]) -> bool {
    if s.is_empty() {
        return false;
    }
    if s.iter().all(|&c| is_digit(c)) {
        return true;
    }
    let Some(first_comma) = s.iter().position(|&c| c == ',') else {
        return false;
    };
    if first_comma == 0 || first_comma > 3 || s[0] == '0' {
        return false;
    }
    if !s[..first_comma].iter().all(|&c| is_digit(c)) {
        return false;
    }
    let rest = &s[first_comma..];
    rest.len().is_multiple_of(4)
        && rest
            .chunks(4)
            .all(|g| g[0] == ',' && g[1..].iter().all(|&c| is_digit(c)))
}

/// `hasNextInt()` / `nextInt()` on one token: the integer pattern
/// `[-+]? numeral`, then `processIntegerToken` (drop the commas) and
/// `Integer.parseInt`.
pub(crate) fn scan_int(token: &str) -> IntScan {
    let chars: Vec<char> = token.chars().collect();
    let body = match chars.first() {
        Some('-' | '+') => &chars[1..],
        _ => &chars[..],
    };
    if !matches_numeral(body) {
        return IntScan::NoMatch;
    }
    let processed: String = token.chars().filter(|&c| c != ',').collect();
    match super::num::parse_int(&processed) {
        Ok(v) => IntScan::Value(v),
        Err(_) => IntScan::Overflow(processed),
    }
}

/// Scanner's `en_US` decimal: `[-+]? (numeral | numeral . digit* | . digit+)`
/// followed by an optional `[eE] [+-]? digit+`.
fn matches_decimal(body: &[char]) -> bool {
    let (mantissa, exponent) = match body.iter().position(|&c| c == 'e' || c == 'E') {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    if let Some(e) = exponent {
        let digits = match e.first() {
            Some('+' | '-') => &e[1..],
            _ => e,
        };
        if digits.is_empty() || !digits.iter().all(|&c| is_digit(c)) {
            return false;
        }
    }
    match mantissa.iter().position(|&c| c == '.') {
        None => matches_numeral(mantissa),
        Some(dot) => {
            let int_part = &mantissa[..dot];
            let frac = &mantissa[dot + 1..];
            if !frac.iter().all(|&c| is_digit(c)) {
                false
            } else if int_part.is_empty() {
                !frac.is_empty()
            } else {
                matches_numeral(int_part)
            }
        }
    }
}

/// Scanner's hex float: `[-+]? 0[xX] hex* . hex+ ([pP] [-+]? [0-9]+)?`.
/// The dot is required; the exponent is not (but `parseDouble` needs it).
fn matches_hex_float(body: &[char]) -> bool {
    let rest = match body {
        ['0', 'x' | 'X', rest @ ..] => rest,
        _ => return false,
    };
    let Some(dot) = rest.iter().position(|&c| c == '.') else {
        return false;
    };
    if !rest[..dot].iter().all(char::is_ascii_hexdigit) {
        return false;
    }
    let after = &rest[dot + 1..];
    let frac_len = after.iter().take_while(|c| c.is_ascii_hexdigit()).count();
    if frac_len == 0 {
        return false;
    }
    match &after[frac_len..] {
        [] => true,
        ['p' | 'P', exp @ ..] => {
            let digits = match exp.first() {
                Some('+' | '-') => &exp[1..],
                _ => exp,
            };
            !digits.is_empty() && digits.iter().all(char::is_ascii_digit)
        }
        _ => false,
    }
}

/// `hasNextDouble()` / `nextDouble()` on one token: the float pattern
/// (decimal, hex float, or `NaN`/`Infinity`/`\u{221E}` with a sign), then
/// `processFloatToken` (drop commas, turn each non-ASCII BMP digit into its
/// ASCII value) and `Double.parseDouble`.
pub(crate) fn scan_double(token: &str) -> DoubleScan {
    let chars: Vec<char> = token.chars().collect();
    let body = match chars.first() {
        Some('-' | '+') => &chars[1..],
        _ => &chars[..],
    };
    let non_number = matches!(
        body.iter().collect::<String>().as_str(),
        "NaN" | "Infinity" | "\u{221E}"
    );
    if !(non_number || matches_decimal(body) || matches_hex_float(body)) {
        return DoubleScan::NoMatch;
    }
    let mut processed = String::new();
    for c in token.chars().filter(|&c| c != ',') {
        match super::num::java_digit(c) {
            Some(d) if u32::from(c) <= 0xFFFF => processed.push(char::from(b'0' + d as u8)),
            _ => processed.push(c),
        }
    }
    match super::num::parse_double(&processed) {
        Ok(v) => DoubleScan::Value(v),
        Err(e) => DoubleScan::Unparsable(
            e.strip_prefix("java.lang.NumberFormatException: ")
                .unwrap_or(&e)
                .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_pattern() {
        assert_eq!(scan_int("12"), IntScan::Value(12));
        assert_eq!(scan_int("1,000"), IntScan::Value(1000));
        assert_eq!(scan_int("0,000"), IntScan::NoMatch);
        assert_eq!(
            scan_int("99999999999"),
            IntScan::Overflow("99999999999".to_string())
        );
    }
}
