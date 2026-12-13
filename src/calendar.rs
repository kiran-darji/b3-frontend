//! Calendar arithmetic for the date picker: which month, how many days,
//! which weekday it starts on. Dates are ISO strings (`YYYY-MM-DD`), as
//! in the posts.

use crate::posts::MONTHS;

/// One calendar month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Month {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
}

impl Month {
    /// The month an ISO date falls in, if it's a valid date's month.
    #[must_use]
    pub fn of(iso: &str) -> Option<Self> {
        let mut parts = iso.splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        (1..=12).contains(&month).then_some(Self { year, month })
    }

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

    /// ISO date of a day in this month.
    #[must_use]
    pub fn date(self, day: u32) -> String {
        format!("{:04}-{:02}-{day:02}", self.year, self.month)
    }
}

const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEC_2026: Month = Month {
        year: 2026,
        month: 12,
    };

    #[test]
    fn month_of_iso_date() {
        assert_eq!(Month::of("2026-12-13"), Some(DEC_2026));
        assert_eq!(Month::of("2026-13-01"), None);
        assert_eq!(Month::of(""), None);
    }

    #[test]
    fn previous_and_next_cross_years() {
        let jan_2027 = Month {
            year: 2027,
            month: 1,
        };
        assert_eq!(DEC_2026.next(), jan_2027);
        assert_eq!(jan_2027.previous(), DEC_2026);
    }

    #[test]
    fn days_in_month_with_leap_years() {
        let feb = |year| Month { year, month: 2 }.days();
        assert_eq!(
            (feb(2024), feb(2026), feb(1900), feb(2000)),
            (29, 28, 28, 29)
        );
        assert_eq!(DEC_2026.days(), 31);
        assert_eq!(
            Month {
                year: 2026,
                month: 11
            }
            .days(),
            30
        );
    }

    #[test]
    fn first_weekday_monday_based() {
        // 1 Dec 2026 is a Tuesday; 1 Feb 2026 a Sunday; 1 Jan 2024 a Monday.
        assert_eq!(DEC_2026.first_weekday(), 1);
        assert_eq!(
            Month {
                year: 2026,
                month: 2
            }
            .first_weekday(),
            6
        );
        assert_eq!(
            Month {
                year: 2024,
                month: 1
            }
            .first_weekday(),
            0
        );
    }

    #[test]
    fn label_and_dates() {
        assert_eq!(DEC_2026.label(), "December 2026");
        assert_eq!(DEC_2026.date(5), "2026-12-05");
    }
}
