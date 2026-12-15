//! Checks the number helpers against `number_oracle.tsv`, which Java 21
//! itself wrote (`rust/tools/oracle/NumberOracle.java`, regenerated with
//! `rust/tools/oracle/regen.sh`). Each line is `kind TAB input TAB result`,
//! with non-ASCII text written as `\uXXXX` UTF-16 escapes.

use super::io::{scan_double, scan_int, DoubleScan, IntScan};
use super::num::{double_to_string, fixed, java_digit, parse_double, parse_int};
use std::collections::HashMap;

const ORACLE: &str = include_str!("number_oracle.tsv");

/// Undoes `NumberOracle.esc`: `\uXXXX` UTF-16 units, surrogate pairs joined.
fn unescape(s: &str) -> String {
    let mut units: Vec<u16> = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'u') {
            let hex = s.get(i + 2..i + 6).unwrap_or_default();
            units.push(u16::from_str_radix(hex, 16).unwrap_or_default());
            i += 6;
        } else {
            units.push(u16::from(b[i]));
            i += 1;
        }
    }
    String::from_utf16_lossy(&units)
}

fn double_from(input: &str) -> f64 {
    if input == "NaN" {
        return f64::NAN;
    }
    let bits = u64::from_str_radix(input.trim_start_matches("0x"), 16).unwrap_or_default();
    f64::from_bits(bits)
}

fn rust_result(kind: &str, input: &str) -> Option<String> {
    let text = |r: Result<String, String>| r.unwrap_or_else(|e| e);
    Some(match kind {
        "parseInt" => text(parse_int(input).map(|v| v.to_string())),
        "parseDouble" => text(parse_double(input).map(double_to_string)),
        "nextInt" => match scan_int(input) {
            IntScan::Value(v) => format!("int {v}"),
            IntScan::NoMatch => "no java.util.InputMismatchException".to_string(),
            IntScan::Overflow(p) => {
                format!("no java.util.InputMismatchException: For input string: \"{p}\"")
            }
        },
        "nextDouble" => match scan_double(input) {
            DoubleScan::Value(v) => format!("double {}", double_to_string(v)),
            DoubleScan::NoMatch => "no java.util.InputMismatchException".to_string(),
            DoubleScan::Unparsable(m) => format!("no java.util.InputMismatchException: {m}"),
        },
        "toString" => double_to_string(double_from(input)),
        "format2" => fixed(double_from(input), 2),
        "format1" => fixed(double_from(input), 1),
        "format0" => fixed(double_from(input), 0),
        _ => return None,
    })
}

#[test]
fn number_helpers_match_java() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for line in ORACLE.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(kind), Some(input), Some(expected)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let input = unescape(input);
        let expected = unescape(expected);
        if let Some(actual) = rust_result(kind, &input) {
            checked += 1;
            if actual != expected {
                failures.push(format!(
                    "{kind} {input:?}: java {expected:?}, rust {actual:?}"
                ));
            }
        }
    }
    assert!(checked > 4000, "only {checked} oracle lines checked");
    assert!(
        failures.is_empty(),
        "{} of {checked} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_code_point_digit_matches_java() {
    let java: HashMap<u32, u32> = ORACLE
        .lines()
        .filter_map(|l| l.strip_prefix("digit\t"))
        .filter_map(|l| {
            let (cp, value) = l.split_once('\t')?;
            Some((u32::from_str_radix(cp, 16).ok()?, value.parse().ok()?))
        })
        .collect();
    assert!(java.len() > 600);
    for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
        assert_eq!(
            java_digit(c),
            java.get(&u32::from(c)).copied(),
            "U+{:04X}",
            u32::from(c)
        );
    }
}

/// `case` lines: `cp TAB upper;lower;simpleUpper;simpleLower`, where upper
/// and lower are space-separated code points of the full string mapping.
fn java_case_table() -> HashMap<u32, [String; 4]> {
    let mut table = HashMap::new();
    for l in ORACLE.lines().filter_map(|l| l.strip_prefix("case\t")) {
        let Some((cp, rest)) = l.split_once('\t') else {
            continue;
        };
        let parts: Vec<&str> = rest.split(';').collect();
        let decode = |s: &str| -> String {
            s.split(' ')
                .filter_map(|h| u32::from_str_radix(h, 16).ok())
                .filter_map(char::from_u32)
                .collect()
        };
        if let (Ok(cp), [up, lo, su, sl]) = (u32::from_str_radix(cp, 16), parts.as_slice()) {
            table.insert(cp, [decode(up), decode(lo), decode(su), decode(sl)]);
        }
    }
    table
}

#[test]
fn case_mapping_matches_java_for_every_code_point() {
    use super::text::{lower, simple_lower, simple_upper, upper};
    let java = java_case_table();
    assert!(java.len() > 2000);
    let mut failures = Vec::new();
    for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
        let s = c.to_string();
        let expected = java
            .get(&u32::from(c))
            .cloned()
            .unwrap_or_else(|| [s.clone(), s.clone(), s.clone(), s.clone()]);
        let actual = [
            upper(&s),
            lower(&s),
            simple_upper(c).to_string(),
            simple_lower(c).to_string(),
        ];
        if actual != expected {
            failures.push(format!(
                "U+{:04X}: java {expected:?}, rust {actual:?}",
                u32::from(c)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn string_case_matches_java() {
    use super::text::{lower, upper};
    for line in ORACLE.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(kind), Some(input), Some(expected)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let (input, expected) = (unescape(input), unescape(expected));
        match kind {
            "upper" => assert_eq!(upper(&input), expected, "upper {input:?}"),
            "lower" => assert_eq!(lower(&input), expected, "lower {input:?}"),
            _ => {}
        }
    }
}

#[test]
fn equals_ignore_case_matches_java() {
    use super::text::{eq_ignore_case, simple_lower, simple_upper};
    let mut failures = Vec::new();
    for l in ORACLE.lines().filter_map(|l| l.strip_prefix("eqic\t")) {
        let Some((cp, equal)) = l.split_once('\t') else {
            continue;
        };
        let Some(c) = u32::from_str_radix(cp, 16).ok().and_then(char::from_u32) else {
            continue;
        };
        let java: Vec<char> = equal
            .split(' ')
            .filter_map(|h| u32::from_str_radix(h, 16).ok())
            .filter_map(char::from_u32)
            .collect();
        let mut candidates: Vec<char> = ('A'..='Z').chain('a'..='z').collect();
        candidates.extend([simple_upper(c), simple_lower(c)]);
        for other in candidates.into_iter().filter(|&o| o != c) {
            let expected = java.contains(&other);
            if eq_ignore_case(&c.to_string(), &other.to_string()) != expected {
                failures.push(format!("{c:?} vs {other:?}: java {expected}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
