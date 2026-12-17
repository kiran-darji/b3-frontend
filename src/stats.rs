//! Numbers for the Analytics page, generated at build time by
//! `build/stats.rs` from the daily snapshot (`content/stats.json`), plus
//! the arithmetic the page needs to show them. See the README.

use crate::dates::Date;

/// Days of site analytics the page shows (and the most it charts).
pub const WINDOW_DAYS: i32 = 90;

/// Everything on the Analytics page.
pub struct Stats {
    /// Made-up numbers from `content/stats.sample.json` (debug builds only).
    pub sample: bool,
    /// The day the snapshot was fetched (UTC).
    pub updated: Date,
    pub site: Site,
    pub github: GitHub,
}

/// This website, from Cloudflare Web Analytics. The top lists cover the
/// last [`WINDOW_DAYS`] days; `days` holds every day recorded.
pub struct Site {
    /// Only days with page views, oldest first.
    pub days: &'static [SiteDay],
    pub pages: &'static [Count],
    /// Two-letter country codes, e.g. "GB".
    pub countries: &'static [Count],
    pub devices: &'static [Count],
    pub browsers: &'static [Count],
    pub systems: &'static [Count],
    /// Other sites that linked here, counted in visits.
    pub referrers: &'static [Count],
}

pub struct SiteDay {
    pub date: Date,
    /// Pages loaded, including moves between pages.
    pub views: u64,
    /// Arrivals from another site or typed in: a page view whose referrer
    /// isn't this site.
    pub visits: u64,
}

/// A label and how many, e.g. a page and its views. Lists are biggest first.
pub struct Count {
    pub label: &'static str,
    pub count: u64,
}

/// My public GitHub repos and activity.
pub struct GitHub {
    /// The contribution calendar for about the last year, oldest first.
    pub contributions: &'static [Contribution],
    pub repos: &'static [Repo],
    /// Bytes of code, across all the repos.
    pub languages: &'static [Count],
    /// All repos' views and clones per day, since tracking began, oldest first.
    pub traffic: &'static [TrafficDay],
    /// Sites linking to the repos, over the last 14 days.
    pub referrers: &'static [Count],
    /// The most viewed pages in the repos, over the last 14 days.
    pub paths: &'static [Count],
}

pub struct Contribution {
    pub date: Date,
    pub count: u64,
}

pub struct Repo {
    pub name: &'static str,
    pub description: Option<&'static str>,
    pub url: &'static str,
    pub language: Option<&'static str>,
    pub stars: u64,
    pub forks: u64,
    pub watchers: u64,
    pub archived: bool,
    /// Views and clones since tracking began.
    pub views: u64,
    pub clones: u64,
}

pub struct TrafficDay {
    pub date: Date,
    pub views: u64,
    pub clones: u64,
}

// Defines `pub static STATS: Option<Stats>`: `None` in a release build
// without a snapshot.
include!(concat!(env!("OUT_DIR"), "/stats.rs"));

impl Stats {
    /// The first day of the site's window: [`WINDOW_DAYS`] days up to
    /// `updated`.
    #[must_use]
    pub fn window_start(&self) -> Date {
        self.updated.add_days(1 - WINDOW_DAYS)
    }

    /// Page views and visits in the window.
    #[must_use]
    pub fn site_totals(&self) -> (u64, u64) {
        let start = self.window_start();
        self.site
            .days
            .iter()
            .filter(|day| day.date >= start)
            .fold((0, 0), |(views, visits), day| {
                (views + day.views, visits + day.visits)
            })
    }

    /// Page views per day across the window, with 0 for days without any.
    #[must_use]
    pub fn site_series(&self) -> Vec<(Date, u64)> {
        daily(
            self.site.days.iter().map(|day| (day.date, day.views)),
            self.window_start(),
            self.updated,
        )
    }

    /// The first day of repo traffic to chart: when tracking began, or the
    /// window's start if that's longer ago. `None` before any traffic.
    #[must_use]
    pub fn traffic_start(&self) -> Option<Date> {
        let first = self.github.traffic.first()?.date;
        Some(first.max(self.window_start()))
    }

    /// Repo views per day, from [`Self::traffic_start`].
    #[must_use]
    pub fn traffic_series(&self) -> Vec<(Date, u64)> {
        self.traffic_start().map_or_else(Vec::new, |start| {
            daily(
                self.github.traffic.iter().map(|day| (day.date, day.views)),
                start,
                self.updated,
            )
        })
    }
}

/// One value per day from `first` to `last`, taking each from `days` (in
/// any order) and 0 for days it lacks; days outside the range are ignored.
#[must_use]
pub fn daily(days: impl Iterator<Item = (Date, u64)>, first: Date, last: Date) -> Vec<(Date, u64)> {
    let mut series = Vec::new();
    let mut date = first;
    while date <= last {
        series.push((date, 0));
        date = date.add_days(1);
    }
    for (date, value) in days {
        if let Ok(index) = series.binary_search_by(|(day, _)| day.cmp(&date)) {
            series[index].1 += value;
        }
    }
    series
}

/// A round number at or above `max` for the top of a chart's scale:
/// 1, 2 or 5 times a power of ten (at least 1).
#[must_use]
pub fn nice_ceiling(max: u64) -> u64 {
    let mut power = 1u64;
    loop {
        for step in [1u64, 2, 5] {
            match step.checked_mul(power) {
                Some(candidate) if candidate >= max => return candidate,
                Some(_) => {}
                None => return u64::MAX,
            }
        }
        let Some(next) = power.checked_mul(10) else {
            return u64::MAX;
        };
        power = next;
    }
}

/// "1,234,567".
#[must_use]
pub fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A share of a total, rounded: "42%", or "<1%" for a small non-zero share.
#[must_use]
pub fn percent(part: u64, total: u64) -> String {
    if total == 0 || part == 0 {
        return "0%".to_owned();
    }
    let share = part.saturating_mul(100) / total;
    if share == 0 {
        "<1%".to_owned()
    } else {
        // Round to nearest rather than down.
        let rounded = (part.saturating_mul(200) / total).div_ceil(2);
        format!("{rounded}%")
    }
}

/// The flag emoji for a two-letter country code ("GB" → 🇬🇧), if it is one.
#[must_use]
pub fn flag(code: &str) -> Option<String> {
    let bytes = code.as_bytes();
    if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_uppercase) {
        return None;
    }
    bytes
        .iter()
        .map(|&letter| char::from_u32(0x1F1E6 + u32::from(letter - b'A')))
        .collect()
}

/// How dark a contribution-calendar cell is: 0 for none, then 1 to 4 in
/// equal steps up to `max`.
#[must_use]
pub fn level(count: u64, max: u64) -> u8 {
    if count == 0 || max == 0 {
        return 0;
    }
    let step = (count.min(max) * 4).div_ceil(max);
    u8::try_from(step).unwrap_or(4).clamp(1, 4)
}

/// "desktop" → "Desktop": Cloudflare's device types are lowercase.
#[must_use]
pub fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(iso: &str) -> Date {
        Date::parse(iso).unwrap()
    }

    #[test]
    fn daily_fills_gaps_and_ignores_outside_days() {
        let days = [
            (date("2026-11-29"), 7), // before the range
            (date("2026-12-02"), 3),
            (date("2026-11-30"), 1),
        ];
        let series = daily(days.into_iter(), date("2026-11-30"), date("2026-12-02"));
        assert_eq!(
            series,
            vec![
                (date("2026-11-30"), 1),
                (date("2026-12-01"), 0),
                (date("2026-12-02"), 3),
            ]
        );
    }

    #[test]
    fn daily_is_empty_for_a_backwards_range() {
        let series = daily(std::iter::empty(), date("2026-12-02"), date("2026-12-01"));
        assert!(series.is_empty());
    }

    #[test]
    fn nice_ceilings() {
        assert_eq!(nice_ceiling(0), 1);
        assert_eq!(nice_ceiling(1), 1);
        assert_eq!(nice_ceiling(3), 5);
        assert_eq!(nice_ceiling(7), 10);
        assert_eq!(nice_ceiling(10), 10);
        assert_eq!(nice_ceiling(11), 20);
        assert_eq!(nice_ceiling(420), 500);
    }

    #[test]
    fn groups_digits() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1000), "1,000");
        assert_eq!(group_digits(1_234_567), "1,234,567");
    }

    #[test]
    fn percents() {
        assert_eq!(percent(0, 10), "0%");
        assert_eq!(percent(1, 0), "0%");
        assert_eq!(percent(1, 1000), "<1%");
        assert_eq!(percent(1, 3), "33%");
        assert_eq!(percent(2, 3), "67%");
        assert_eq!(percent(5, 5), "100%");
    }

    #[test]
    fn flags() {
        assert_eq!(flag("GB").as_deref(), Some("🇬🇧"));
        assert_eq!(flag("gb"), None);
        assert_eq!(flag("GBR"), None);
        assert_eq!(flag(""), None);
    }

    #[test]
    fn levels() {
        assert_eq!(level(0, 10), 0);
        assert_eq!(level(1, 10), 1);
        assert_eq!(level(5, 10), 2);
        assert_eq!(level(6, 10), 3);
        assert_eq!(level(10, 10), 4);
        assert_eq!(level(3, 0), 0);
    }

    #[test]
    fn capitalises() {
        assert_eq!(capitalise("desktop"), "Desktop");
        assert_eq!(capitalise(""), "");
    }

    #[test]
    fn snapshot_is_ordered() {
        // Holds for the sample (debug builds) and any real snapshot.
        let Some(stats) = &STATS else { return };
        assert!(stats.site.days.windows(2).all(|w| w[0].date < w[1].date));
        assert!(
            stats
                .github
                .traffic
                .windows(2)
                .all(|w| w[0].date < w[1].date)
        );
        let contributions = stats.github.contributions;
        assert!(contributions.windows(2).all(|w| w[0].date < w[1].date));
        for list in [
            stats.site.pages,
            stats.site.countries,
            stats.github.languages,
        ] {
            assert!(list.windows(2).all(|w| w[0].count >= w[1].count));
        }
    }
}
