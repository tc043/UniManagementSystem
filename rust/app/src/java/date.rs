//! `java.time.LocalDate`, limited to what the program uses.

use chrono::{Datelike, Duration, NaiveDate};
use std::fmt;

/// Name of the environment variable that pins "today" (`yyyy-MM-dd`).
///
/// Test seam only: the golden cases were recorded on a known date, and the
/// replay pins the port to that date. Unset, `now()` is the local date, as
/// `LocalDate.now()` is in Java.
pub const TODAY_ENV: &str = "UMS_TODAY";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct LocalDate(NaiveDate);

impl LocalDate {
    /// `LocalDate.now()`.
    pub fn now() -> Self {
        if let Ok(pinned) = std::env::var(TODAY_ENV) {
            if let Ok(date) = NaiveDate::parse_from_str(&pinned, "%Y-%m-%d") {
                return Self(date);
            }
        }
        Self(chrono::Local::now().date_naive())
    }

    /// `LocalDate.parse(text, ofPattern("dd-MM-yyyy"))` for the program's
    /// own constant seed dates.
    pub fn dmy(day: u32, month: u32, year: i32) -> Self {
        Self(NaiveDate::from_ymd_opt(year, month, day).unwrap_or(NaiveDate::MIN))
    }

    pub fn plus_days(self, days: i64) -> Self {
        Self(self.0 + Duration::days(days))
    }

    pub fn plus_weeks(self, weeks: i64) -> Self {
        self.plus_days(weeks * 7)
    }

    pub fn is_before(self, other: Self) -> bool {
        self.0 < other.0
    }

    /// `compareTo`: Java returns the year difference, else the month
    /// difference, else the day difference.
    pub fn compare_to(self, other: Self) -> i32 {
        let dy = self.0.year() - other.0.year();
        if dy != 0 {
            return dy;
        }
        let dm = i32::try_from(self.0.month()).unwrap_or(0)
            - i32::try_from(other.0.month()).unwrap_or(0);
        if dm != 0 {
            return dm;
        }
        i32::try_from(self.0.day()).unwrap_or(0) - i32::try_from(other.0.day()).unwrap_or(0)
    }

    /// `format(DateTimeFormatter.ofPattern("dd-MM-yyyy"))`.
    pub fn format_dmy(self) -> String {
        format!(
            "{:02}-{:02}-{:04}",
            self.0.day(),
            self.0.month(),
            self.0.year()
        )
    }
}

impl fmt::Display for LocalDate {
    /// `LocalDate.toString()`: ISO `yyyy-MM-dd`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}",
            self.0.year(),
            self.0.month(),
            self.0.day()
        )
    }
}

/// `String.valueOf(date)` for a nullable date.
pub fn opt_to_string(date: Option<LocalDate>) -> String {
    date.map_or_else(|| "null".to_string(), |d| d.to_string())
}
