//! Java number formatting and parsing.
//!
//! * `Double.toString` (JDK 19+ shortest-digits algorithm),
//! * `String.format("%.Nf")` (shortest digits, then `RoundingMode.HALF_UP`),
//! * `Integer.parseInt` and `Double.parseDouble` including their exceptions.

/// `(digits, exponent)` of a decimal written as Rust's `{:e}` writes it:
/// the value is `d1.d2d3... * 10^exponent`.
fn sci_digits(s: &str) -> (Vec<u8>, i32) {
    let (mantissa, exp) = s.split_once('e').unwrap_or((s, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    (digits, exp)
}

/// The digits `Double.toString` picks for a finite, positive double, as
/// `(digits, exponent)` with the value `d1.d2d3... * 10^exponent`.
///
/// Java (JDK 19+) takes the shortest length `n` that still rounds back to
/// the double (at least 2), and among the decimals of that length that do,
/// the one closest to the double, ties to an even last digit. Rust's `{:e}`
/// gives the shortest length but not always the closest digits, and stops
/// at one digit (`5e-324` where Java prints `4.9E-324`).
fn shortest_digits(abs: f64) -> (Vec<u8>, i32) {
    thousandths(abs).unwrap_or_else(|| any_digits(abs))
}

fn any_digits(abs: f64) -> (Vec<u8>, i32) {
    let shortest = sci_digits(&format!("{abs:e}"));
    let n = shortest.0.len().max(2);
    // The decimal of length n closest to abs (Rust rounds exactly, ties even).
    let (closest, exp) = sci_digits(&format!("{abs:.*e}", n - 1));
    let m: u64 = closest.iter().fold(0, |acc, &d| acc * 10 + u64::from(d));
    let scale = exp - i32::try_from(n).unwrap_or(0) + 1;
    let round_trips = |m: u64| format!("{m}e{scale}").parse::<f64>().ok() == Some(abs);
    // If the closest is outside the rounding interval, the one in it is a
    // neighbour on the wider side.
    let chosen = [Some(m), m.checked_add(1), m.checked_sub(1)]
        .into_iter()
        .flatten()
        .find(|&m| m > 0 && round_trips(m));
    let Some(m) = chosen else {
        return shortest;
    };
    digits_of(m, scale)
}

/// The digits of `m * 10^scale`.
fn digits_of(m: u64, scale: i32) -> (Vec<u8>, i32) {
    let mut digits: Vec<u8> = m.to_string().bytes().map(|b| b - b'0').collect();
    let exp = scale + i32::try_from(digits.len()).unwrap_or(0) - 1;
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    (digits, exp)
}

/// The same for whole thousandths, as nearly all amounts are, and much faster:
/// each time the data is saved, every amount is written. Two decimals of up to
/// 15 digits are never the same double, so no others would do.
fn thousandths(abs: f64) -> Option<(Vec<u8>, i32)> {
    if !(1e-3..4e6).contains(&abs) {
        return None;
    }
    let m = (abs * 1000.0 + 0.5) as u32;
    (f64::from(m) / 1000.0 == abs).then(|| digits_of(u64::from(m), -3))
}

/// `Double.toString(d)` / `String.valueOf(d)` / `"" + d`.
pub fn double_to_string(d: f64) -> String {
    if d.is_nan() {
        return "NaN".to_string();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let sign = if d.is_sign_negative() { "-" } else { "" };
    if d == 0.0 {
        return format!("{sign}0.0");
    }
    let abs = d.abs();
    let (digits, exp) = shortest_digits(abs);
    let ds: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    if (1e-3..1e7).contains(&abs) {
        if exp >= 0 {
            let int_len = usize::try_from(exp + 1).unwrap_or(0);
            let mut int_part = String::new();
            let mut frac_part = String::new();
            for (i, c) in ds.chars().enumerate() {
                if i < int_len {
                    int_part.push(c);
                } else {
                    frac_part.push(c);
                }
            }
            while int_part.len() < int_len {
                int_part.push('0');
            }
            if frac_part.is_empty() {
                frac_part.push('0');
            }
            format!("{sign}{int_part}.{frac_part}")
        } else {
            let zeros = usize::try_from(-exp - 1).unwrap_or(0);
            format!("{sign}0.{}{ds}", "0".repeat(zeros))
        }
    } else {
        let first = &ds[..1];
        let rest = if ds.len() > 1 { &ds[1..] } else { "0" };
        format!("{sign}{first}.{rest}E{exp}")
    }
}

/// `String.format("%.{prec}f", d)`.
pub fn fixed(d: f64, prec: usize) -> String {
    if d.is_nan() {
        return "NaN".to_string();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let sign = if d.is_sign_negative() { "-" } else { "" };
    let (digits, exp) = if d == 0.0 {
        (vec![0u8], 0)
    } else {
        shortest_digits(d.abs())
    };
    // Lay the digits out on a fixed grid: position 0 is the units digit.
    // value = sum digits[i] * 10^(exp - i)
    let top = exp.max(0);
    let bottom = -i32::try_from(prec).unwrap_or(0);
    // grid[k] holds the digit for 10^(top - k)
    let len = usize::try_from(top - bottom + 1).unwrap_or(1);
    let mut grid = vec![0u8; len];
    let mut round_up = false;
    for (i, &dig) in digits.iter().enumerate() {
        let power = exp - i32::try_from(i).unwrap_or(0);
        if power >= bottom {
            let k = usize::try_from(top - power).unwrap_or(0);
            grid[k] = dig;
        } else if power == bottom - 1 {
            round_up = dig >= 5;
        }
    }
    if round_up {
        let mut k = grid.len();
        let mut carry = true;
        while carry && k > 0 {
            k -= 1;
            if grid[k] == 9 {
                grid[k] = 0;
            } else {
                grid[k] += 1;
                carry = false;
            }
        }
        if carry {
            grid.insert(0, 1);
        }
    }
    let int_len = grid.len() - prec;
    let int_part: String = grid[..int_len]
        .iter()
        .map(|d| char::from(b'0' + d))
        .collect();
    let int_part = {
        let trimmed = int_part.trim_start_matches('0');
        if trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    };
    if prec == 0 {
        return format!("{sign}{int_part}");
    }
    let frac: String = grid[int_len..]
        .iter()
        .map(|d| char::from(b'0' + d))
        .collect();
    format!("{sign}{int_part}.{frac}")
}

/// The zero of every run of Unicode decimal digits Java 21 knows: the code
/// points where `Character.digit(cp, 10) == 0`. Each zero is followed by the
/// digits one to nine. Taken from `number_oracle.tsv`; the oracle test checks
/// every code point against it.
const DIGIT_ZEROS: [u32; 68] = [
    0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66,
    0xDE6, 0xE50, 0xED0, 0xF20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90,
    0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10,
    0x104A0, 0x10D30, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650,
    0x116C0, 0x11730, 0x118E0, 0x11950, 0x11C50, 0x11D50, 0x11DA0, 0x11F50, 0x16A60, 0x16AC0,
    0x16B50, 0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0, 0x1E950,
    0x1FBF0,
];

/// `Character.digit(codePoint, 10)`: the value of any Unicode decimal digit.
pub fn java_digit(c: char) -> Option<u32> {
    let cp = u32::from(c);
    let i = DIGIT_ZEROS.partition_point(|&z| z <= cp);
    let zero = DIGIT_ZEROS[i.checked_sub(1)?];
    let d = cp - zero;
    (d < 10).then_some(d)
}

/// `Character.digit(ch, 10)` on one UTF-16 unit: a supplementary-plane
/// digit is two surrogates in Java, and neither is a digit.
fn java_digit_bmp(c: char) -> Option<u32> {
    if u32::from(c) > 0xFFFF {
        None
    } else {
        java_digit(c)
    }
}

fn number_format(input: &str) -> String {
    format!("java.lang.NumberFormatException: For input string: \"{input}\"")
}

/// `Integer.parseInt(s)`; `Err` carries the exception text.
pub fn parse_int(s: &str) -> Result<i32, String> {
    let chars: Vec<char> = s.chars().collect();
    if chars.is_empty() {
        return Err(number_format(s));
    }
    let (negative, start) = match chars[0] {
        '-' => (true, 1),
        '+' => (false, 1),
        _ => (false, 0),
    };
    if start == chars.len() {
        return Err(number_format(s));
    }
    let mut value: i64 = 0;
    for &c in &chars[start..] {
        let Some(digit) = java_digit_bmp(c) else {
            return Err(number_format(s));
        };
        value = value * 10 + i64::from(digit);
        if value > i64::from(i32::MAX) + 1 {
            return Err(number_format(s));
        }
    }
    let value = if negative { -value } else { value };
    i32::try_from(value).map_err(|_| number_format(s))
}

/// `Double.parseDouble(s)`; `Err` carries the exception text.
pub fn parse_double(s: &str) -> Result<f64, String> {
    let t = super::text::trim(s);
    if t.is_empty() {
        return Err("java.lang.NumberFormatException: empty String".to_string());
    }
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    let mut negative = false;
    if chars[0] == '+' || chars[0] == '-' {
        negative = chars[0] == '-';
        i = 1;
    }
    let body: String = chars[i..].iter().collect();
    if body.starts_with("0x") || body.starts_with("0X") {
        return parse_hex(&chars[i + 2..], negative).ok_or_else(|| number_format(&t));
    }
    if body == "NaN" {
        return Ok(f64::NAN);
    }
    if body == "Infinity" {
        return Ok(if negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        });
    }
    // digits [. digits] [e[+-]digits] [fFdD]
    let b: Vec<char> = body.chars().collect();
    let mut j = 0;
    let mut mantissa_digits = 0;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
        mantissa_digits += 1;
    }
    if j < b.len() && b[j] == '.' {
        j += 1;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
            mantissa_digits += 1;
        }
    }
    if mantissa_digits == 0 {
        return Err(number_format(&t));
    }
    if j < b.len() && (b[j] == 'e' || b[j] == 'E') {
        j += 1;
        if j < b.len() && (b[j] == '+' || b[j] == '-') {
            j += 1;
        }
        let start = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j == start {
            return Err(number_format(&t));
        }
    }
    let numeric: String = b[..j].iter().collect();
    if j < b.len() && matches!(b[j], 'f' | 'F' | 'd' | 'D') {
        j += 1;
    }
    if j != b.len() {
        return Err(number_format(&t));
    }
    let value: f64 = numeric.parse().map_err(|_| number_format(&t))?;
    Ok(if negative { -value } else { value })
}

/// The hexadecimal form of `Double.parseDouble`, after the `0x`:
/// `(hex+ .? | hex* . hex+) [pP] [+-]? digit+ [fFdD]?`, rounded to nearest,
/// ties to even, like the JDK.
fn parse_hex(b: &[char], negative: bool) -> Option<f64> {
    let mut j = 0;
    let mut digits: Vec<u32> = Vec::new();
    while let Some(d) = b.get(j).and_then(|c| c.to_digit(16)) {
        digits.push(d);
        j += 1;
    }
    let int_len = digits.len();
    if b.get(j) == Some(&'.') {
        j += 1;
        while let Some(d) = b.get(j).and_then(|c| c.to_digit(16)) {
            digits.push(d);
            j += 1;
        }
    }
    if digits.is_empty() || !matches!(b.get(j), Some('p' | 'P')) {
        return None;
    }
    let frac_len = digits.len() - int_len;
    j += 1;
    let exp_negative = b.get(j) == Some(&'-');
    if matches!(b.get(j), Some('+' | '-')) {
        j += 1;
    }
    let exp_start = j;
    let mut exp: i64 = 0;
    while let Some(d) = b
        .get(j)
        .filter(|c| c.is_ascii_digit())
        .and_then(|c| c.to_digit(10))
    {
        // Saturate: anything this large is already zero or infinity.
        exp = (exp * 10 + i64::from(d)).min(1 << 40);
        j += 1;
    }
    if j == exp_start {
        return None;
    }
    if matches!(b.get(j), Some('f' | 'F' | 'd' | 'D')) {
        j += 1;
    }
    if j != b.len() {
        return None;
    }
    let exp = if exp_negative { -exp } else { exp };
    let signed = |v: f64| if negative { -v } else { v };

    // Up to 31 significant hex digits exactly; the rest only as "sticky".
    let mut m: u128 = 0;
    let mut kept = 0;
    let mut dropped: i64 = 0;
    let mut sticky = false;
    for d in digits.iter().copied().skip_while(|&d| d == 0) {
        if kept < 31 {
            m = (m << 4) | u128::from(d);
            kept += 1;
        } else {
            dropped += 1;
            sticky |= d != 0;
        }
    }
    if m == 0 {
        return Some(signed(0.0));
    }
    let frac_len = i64::try_from(frac_len).ok()?;
    // value = m * 2^e2 (plus a sticky fraction below m's last bit)
    let e2 = exp - 4 * frac_len + 4 * dropped;
    let bit_len = i64::from(128 - m.leading_zeros());
    let top = bit_len - 1 + e2;
    if top > 1023 {
        return Some(signed(f64::INFINITY));
    }
    let keep = if top >= -1022 { 53 } else { top + 1075 };
    let shift = bit_len - keep;
    let (mut q, mut lsb) = if shift <= 0 {
        (m << (-shift), e2 + shift)
    } else if shift > bit_len {
        return Some(signed(0.0));
    } else {
        let q = m >> shift;
        let rest = m & ((1u128 << shift) - 1);
        let half = 1u128 << (shift - 1);
        let up = rest > half || (rest == half && (sticky || q & 1 == 1));
        (q + u128::from(up), e2 + shift)
    };
    if q == 1 << 53 {
        q >>= 1;
        lsb += 1;
    }
    let q = u64::try_from(q).ok()?;
    let bits = if q < 1 << 52 {
        q // subnormal: lsb is 2^-1074
    } else {
        let biased = lsb + 1075;
        if biased >= 2047 {
            return Some(signed(f64::INFINITY));
        }
        (u64::try_from(biased).ok()? << 52) | (q & ((1 << 52) - 1))
    };
    Some(signed(f64::from_bits(bits)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_to_string_matches_java() {
        assert_eq!(double_to_string(777.0), "777.0");
        assert_eq!(double_to_string(2299.7), "2299.7");
        assert_eq!(double_to_string(0.001), "0.001");
        assert_eq!(double_to_string(0.0001), "1.0E-4");
        assert_eq!(double_to_string(1e7), "1.0E7");
        assert_eq!(double_to_string(1234567.0), "1234567.0");
        assert_eq!(double_to_string(-0.0), "-0.0");
        assert_eq!(double_to_string(1.5e300), "1.5E300");
    }

    /// The fast way gives what the slow one gives.
    #[test]
    fn thousandths_are_written_like_the_rest() {
        let mut found = 0;
        for i in 1..400_000_u32 {
            // Whole thousandths, the doubles next to them, and quotients.
            let amount = f64::from(i.wrapping_mul(2_654_435_761) >> (i % 32)) / 1000.0;
            let next = f64::from_bits(amount.to_bits() + 1);
            for abs in [amount, next, f64::from(i) / 7.0] {
                if let Some(fast) = thousandths(abs) {
                    assert_eq!(fast, any_digits(abs), "{abs}");
                    found += 1;
                }
            }
        }
        assert!(found > 300_000, "only {found}");
    }

    #[test]
    fn fixed_rounds_half_up() {
        assert_eq!(fixed(0.125, 2), "0.13");
        assert_eq!(fixed(1.005, 2), "1.01");
        assert_eq!(fixed(2299.7, 2), "2299.70");
        assert_eq!(fixed(3.27, 1), "3.3");
        assert_eq!(fixed(9.995, 2), "10.00");
        assert_eq!(fixed(0.0, 2), "0.00");
        assert_eq!(fixed(-0.0, 2), "-0.00");
        assert_eq!(fixed(1e20, 2), "100000000000000000000.00");
        assert_eq!(fixed(0.004, 2), "0.00");
        assert_eq!(fixed(0.005, 2), "0.01");
        assert_eq!(fixed(f64::NAN, 2), "NaN");
    }

    #[test]
    fn parse_int_matches_java() {
        assert_eq!(parse_int("+12"), Ok(12));
        assert_eq!(parse_int("-2147483648"), Ok(i32::MIN));
        assert!(parse_int("2147483648").is_err());
        assert!(parse_int("").is_err());
        assert!(parse_int("-").is_err());
        assert!(parse_int(" 1").is_err());
    }

    #[test]
    fn parse_double_matches_java() {
        assert_eq!(parse_double(" 1.5 "), Ok(1.5));
        assert_eq!(parse_double("1."), Ok(1.0));
        assert_eq!(parse_double(".5d"), Ok(0.5));
        assert_eq!(parse_double("1e3"), Ok(1000.0));
        assert!(parse_double("inf").is_err());
        assert!(parse_double(".").is_err());
        assert!(parse_double("1e").is_err());
    }
}
