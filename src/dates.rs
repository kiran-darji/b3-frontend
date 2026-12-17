//! Dates: a small [`Date`] type, the [`Month`] a calendar shows, and the
//! arithmetic the date filter needs. No time of day or time zone: posts are
//! dated by day.

use std::fmt;

/// Month names, January first.
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A calendar day. Ordered by time (the fields are compared in order).
/// Shown as "5 December 2026".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to the month's length.
    pub day: u32,
}

impl Date {
    /// For dates already known to be real, such as a post's (checked by
    /// `build/`).
    #[must_use]
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    /// `2026-12-05`, if it's a real date.
    #[must_use]
    pub fn parse(iso: &str) -> Option<Self> {
        let mut parts = iso.splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        let date = Self { year, month, day };
        ((1..=12).contains(&month) && (1..=date.month_of().days()).contains(&day)).then_some(date)
    }

    /// `2026-12-05`.
    #[must_use]
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    #[must_use]
    pub const fn month_of(self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }

    /// The date `days` days later (earlier, if negative).
    #[must_use]
    pub fn add_days(self, days: i32) -> Self {
        let mut month = self.month_of();
        let mut day = i64::from(self.day) + i64::from(days);
        while day < 1 {
            month = month.previous();
            day += i64::from(month.days());
        }
        while day > i64::from(month.days()) {
            day -= i64::from(month.days());
            month = month.next();
        }
        // In 1..=31 after the loops.
        month.day(u32::try_from(day).unwrap_or(1))
    }

    /// Monday = 0 to Sunday = 6.
    #[must_use]
    pub const fn weekday(self) -> u32 {
        (self.month_of().first_weekday() + self.day - 1) % 7
    }

    /// The same day `months` months later (earlier, if negative), moved
    /// back to the month's last day if it's shorter (31 Jan + 1 → 28 Feb).
    #[must_use]
    pub fn add_months(self, months: i32) -> Self {
        let mut target = self.month_of();
        for _ in 0..months.unsigned_abs() {
            target = if months < 0 {
                target.previous()
            } else {
                target.next()
            };
        }
        target.day(self.day.min(target.days()))
    }

    /// "Dec": the month's name, shortened.
    fn short_month(self) -> &'static str {
        &self.long_month()[..3]
    }

    fn long_month(self) -> &'static str {
        MONTHS[(self.month - 1) as usize]
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.day, self.long_month(), self.year)
    }
}

/// A range of days, short, for a chip: "5 Dec 2026", "5–13 Dec 2026",
/// "28 Nov – 5 Dec 2026" or "28 Dec 2026 – 3 Jan 2027".
#[must_use]
pub fn short_range(first: Date, last: Date) -> String {
    let (d1, m1, y1) = (first.day, first.short_month(), first.year);
    let (d2, m2, y2) = (last.day, last.short_month(), last.year);
    if first == last {
        format!("{d1} {m1} {y1}")
    } else if first.month_of() == last.month_of() {
        format!("{d1}–{d2} {m2} {y2}")
    } else if y1 == y2 {
        format!("{d1} {m1} – {d2} {m2} {y2}")
    } else {
        format!("{d1} {m1} {y1} – {d2} {m2} {y2}")
    }
}

/// One calendar month. Ordered by time (the fields are compared in order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
}

impl Month {
    #[must_use]
    pub const fn previous(self) -> Self {
        if self.month == 1 {
            Self {
                year: self.year - 1,
                month: 12,
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
            }
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        if self.month == 12 {
            Self {
                year: self.year + 1,
                month: 1,
            }
        } else {
            Self {
                year: self.year,
                month: self.month + 1,
            }
        }
    }

    #[must_use]
    pub const fn days(self) -> u32 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if is_leap_year(self.year) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// Weekday of the 1st, Monday = 0 to Sunday = 6 (weeks start on Monday).
    #[must_use]
    pub const fn first_weekday(self) -> u32 {
        // Sakamoto's method: gives Sunday = 0.
        const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = if self.month < 3 {
            self.year - 1
        } else {
            self.year
        };
        let sunday_first =
            (year + year / 4 - year / 100 + year / 400 + OFFSETS[(self.month - 1) as usize] + 1)
                .rem_euclid(7);
        (sunday_first as u32 + 6) % 7
    }

    /// e.g. "December 2026".
    #[must_use]
    pub fn label(self) -> String {
        format!("{} {}", MONTHS[(self.month - 1) as usize], self.year)
    }

    /// e.g. "Dec 2026".
    #[must_use]
    pub fn short_label(self) -> String {
        format!("{} {}", &MONTHS[(self.month - 1) as usize][..3], self.year)
    }

    /// A day in this month.
    #[must_use]
    pub const fn day(self, day: u32) -> Date {
        Date::new(self.year, self.month, day)
    }
}

const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(iso: &str) -> Date {
        Date::parse(iso).unwrap()
    }

    const fn month(year: i32, month: u32) -> Month {
        Month { year, month }
    }

    #[test]
    fn parses_real_dates_only() {
        assert_eq!(Date::parse("2026-12-05"), Some(Date::new(2026, 12, 5)));
        assert_eq!(Date::parse("2024-02-29"), Some(Date::new(2024, 2, 29)));
        assert_eq!(Date::parse("2026-02-29"), None);
        assert_eq!(Date::parse("2026-13-01"), None);
        assert_eq!(Date::parse("2026-12-32"), None);
        assert_eq!(Date::parse("not a date"), None);
    }

    #[test]
    fn formats_and_orders() {
        assert_eq!(date("2026-12-05").to_string(), "5 December 2026");
        assert_eq!(date("2026-12-05").iso(), "2026-12-05");
        assert!(date("2026-11-30") < date("2026-12-01"));
        assert!(date("2026-12-31") < date("2027-01-01"));
    }

    #[test]
    fn adds_days_across_months_and_years() {
        let plus = |iso, days| date(iso).add_days(days).iso();
        assert_eq!(plus("2026-12-05", 1), "2026-12-06");
        assert_eq!(plus("2026-12-31", 1), "2027-01-01");
        assert_eq!(plus("2027-01-01", -1), "2026-12-31");
        assert_eq!(plus("2024-02-26", 7), "2024-03-04");
        assert_eq!(plus("2026-03-03", -7), "2026-02-24");
    }

    #[test]
    fn adds_months_keeping_the_day_where_possible() {
        let plus = |iso, months| date(iso).add_months(months).iso();
        assert_eq!(plus("2026-12-05", 1), "2027-01-05");
        assert_eq!(plus("2026-01-31", 1), "2026-02-28");
        assert_eq!(plus("2026-03-31", -1), "2026-02-28");
        assert_eq!(plus("2026-01-15", -13), "2024-12-15");
    }

    #[test]
    fn short_ranges() {
        let range = |a, b| short_range(date(a), date(b));
        assert_eq!(range("2026-12-05", "2026-12-05"), "5 Dec 2026");
        assert_eq!(range("2026-12-05", "2026-12-13"), "5–13 Dec 2026");
        assert_eq!(range("2026-11-28", "2026-12-05"), "28 Nov – 5 Dec 2026");
        assert_eq!(
            range("2026-12-28", "2027-01-03"),
            "28 Dec 2026 – 3 Jan 2027"
        );
    }

    #[test]
    fn previous_and_next_cross_years() {
        assert_eq!(month(2026, 12).next(), month(2027, 1));
        assert_eq!(month(2027, 1).previous(), month(2026, 12));
    }

    #[test]
    fn days_in_month_with_leap_years() {
        let feb = |year| month(year, 2).days();
        assert_eq!(
            (feb(2024), feb(2026), feb(1900), feb(2000)),
            (29, 28, 28, 29)
        );
        assert_eq!(month(2026, 12).days(), 31);
        assert_eq!(month(2026, 11).days(), 30);
    }

    #[test]
    fn first_weekday_monday_based() {
        // 1 Dec 2026 is a Tuesday; 1 Feb 2026 a Sunday; 1 Jan 2024 a Monday.
        assert_eq!(month(2026, 12).first_weekday(), 1);
        assert_eq!(month(2026, 2).first_weekday(), 6);
        assert_eq!(month(2024, 1).first_weekday(), 0);
    }

    #[test]
    fn weekday_monday_based() {
        // 17 Dec 2026 is a Thursday; 1 Feb 2026 a Sunday.
        assert_eq!(date("2026-12-17").weekday(), 3);
        assert_eq!(date("2026-02-01").weekday(), 6);
        assert_eq!(date("2024-01-01").weekday(), 0);
    }

    #[test]
    fn month_labels() {
        assert_eq!(month(2026, 12).label(), "December 2026");
        assert_eq!(month(2026, 9).short_label(), "Sep 2026");
        assert!(month(2026, 12) < month(2027, 1));
        assert_eq!(month(2026, 12).day(5), Date::new(2026, 12, 5));
    }
}
