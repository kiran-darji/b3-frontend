//! Filtering the posts list by date and tags. Plain logic, kept apart from
//! the controls (`components::post_filters`) so it can be tested.

use std::collections::BTreeMap;

use crate::posts::{MONTHS, Post, format_date};

/// The current filter. The default shows every post.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// ISO dates (`YYYY-MM-DD`) picked on the calendars; empty when not set.
    /// `start` alone means that one day; with `end` too it's a range,
    /// including both days. `end` without `start` is ignored.
    pub start: String,
    pub end: String,
    /// Selected tags: a post matches if it has any of them.
    pub tags: Vec<&'static str>,
}

impl Filter {
    /// Whether anything is being filtered out.
    #[must_use]
    pub fn is_active(&self) -> bool {
        !self.start.is_empty() || !self.tags.is_empty()
    }

    /// How many filters are on: the date counts as one, plus each tag.
    #[must_use]
    pub fn active_count(&self) -> usize {
        usize::from(!self.start.is_empty()) + self.tags.len()
    }

    #[must_use]
    pub fn matches(&self, post: &Post) -> bool {
        self.matches_date(post.date) && self.matches_tags(post.tags)
    }

    /// The picked dates as `(earliest, latest)`, in order whichever way round
    /// they were picked; both the same for a single day. `None` if no date.
    #[must_use]
    pub fn date_range(&self) -> Option<(&str, &str)> {
        let (start, end) = (self.start.as_str(), self.end.as_str());
        match (start.is_empty(), end.is_empty()) {
            (true, _) => None,
            (false, true) => Some((start, start)),
            // ISO dates compare correctly as strings.
            (false, false) => Some((start.min(end), start.max(end))),
        }
    }

    /// The date filter in words, e.g. "From 5 December 2026 to 13 December
    /// 2026"; `None` if no date is picked.
    #[must_use]
    pub fn date_description(&self) -> Option<String> {
        self.date_range().map(|(first, last)| {
            if first == last {
                format!("On {}", format_date(first))
            } else {
                format!("From {} to {}", format_date(first), format_date(last))
            }
        })
    }

    /// The date filter, short, for its chip: "5 Dec 2026", "5–13 Dec 2026",
    /// "28 Nov – 5 Dec 2026" or "28 Dec 2026 – 3 Jan 2027".
    #[must_use]
    pub fn date_label(&self) -> Option<String> {
        let (first, last) = self.date_range()?;
        let (Some((y1, m1, d1)), Some((y2, m2, d2))) = (split_date(first), split_date(last)) else {
            // Not a real date: show it as it is.
            return Some(if first == last {
                first.to_owned()
            } else {
                format!("{first} – {last}")
            });
        };
        Some(if first == last {
            format!("{d1} {m1} {y1}")
        } else if (y1, m1) == (y2, m2) {
            format!("{d1}–{d2} {m2} {y2}")
        } else if y1 == y2 {
            format!("{d1} {m1} – {d2} {m2} {y2}")
        } else {
            format!("{d1} {m1} {y1} – {d2} {m2} {y2}")
        })
    }

    fn matches_date(&self, date: &str) -> bool {
        self.date_range()
            .is_none_or(|(first, last)| (first..=last).contains(&date))
    }

    fn matches_tags(&self, tags: &[&str]) -> bool {
        self.tags.is_empty() || self.tags.iter().any(|tag| tags.contains(tag))
    }

    #[must_use]
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag)
    }

    /// Select the tag, or unselect it if it's already selected.
    pub fn toggle_tag(&mut self, tag: &'static str) {
        if let Some(index) = self.tags.iter().position(|selected| *selected == tag) {
            self.tags.remove(index);
        } else {
            self.tags.push(tag);
        }
    }
}

/// `2026-12-05` → `("2026", "Dec", 5)`.
fn split_date(iso: &str) -> Option<(&str, &'static str, u32)> {
    let mut parts = iso.splitn(3, '-');
    let year = parts.next()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    let name = MONTHS.get(month.checked_sub(1)?)?;
    Some((year, &name[..3], day))
}

/// Every tag used by `posts`, alphabetically, with how many posts use it.
#[must_use]
pub fn all_tags(posts: &[Post]) -> Vec<(&'static str, usize)> {
    let mut counts = BTreeMap::new();
    for tag in posts.iter().flat_map(|post| post.tags) {
        *counts.entry(*tag).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

/// Tag search: case-insensitive substring match. An empty search matches
/// every tag.
#[must_use]
pub fn tag_matches(tag: &str, search: &str) -> bool {
    let search = search.trim();
    search.is_empty() || tag.to_lowercase().contains(&search.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn post(date: &'static str, tags: &'static [&'static str]) -> Post {
        Post {
            slug: "slug",
            title: "Title",
            date,
            summary: "",
            tags,
            draft: false,
            html: "",
        }
    }

    const RUST: Post = post("2026-12-05", &["rust", "test"]);
    const LEPTOS: Post = post("2026-12-13", &["leptos"]);
    const UNTAGGED: Post = post("2026-11-28", &[]);

    fn dates(start: &str, end: &str) -> Filter {
        Filter {
            start: start.into(),
            end: end.into(),
            ..Filter::default()
        }
    }

    fn tags(tags: &[&'static str]) -> Filter {
        Filter {
            tags: tags.to_vec(),
            ..Filter::default()
        }
    }

    #[test]
    fn default_matches_everything() {
        let all = Filter::default();
        assert!(!all.is_active());
        assert_eq!(all.date_description(), None);
        assert!(
            [RUST, LEPTOS, UNTAGGED]
                .iter()
                .all(|post| all.matches(post))
        );
    }

    #[test]
    fn start_alone_matches_one_day() {
        let day = dates("2026-12-05", "");
        assert!(day.is_active());
        assert!(day.matches(&RUST));
        assert!(!day.matches(&LEPTOS));
        assert_eq!(
            day.date_description().as_deref(),
            Some("On 5 December 2026")
        );
    }

    #[test]
    fn range_includes_both_days() {
        let range = dates("2026-12-05", "2026-12-13");
        assert!(range.matches(&RUST));
        assert!(range.matches(&LEPTOS));
        assert!(!range.matches(&UNTAGGED));
        assert_eq!(
            range.date_description().as_deref(),
            Some("From 5 December 2026 to 13 December 2026")
        );
    }

    #[test]
    fn range_picked_backwards_is_put_in_order() {
        let backwards = dates("2026-12-13", "2026-12-05");
        assert_eq!(backwards.date_range(), Some(("2026-12-05", "2026-12-13")));
        assert!(backwards.matches(&RUST) && !backwards.matches(&UNTAGGED));
    }

    #[test]
    fn end_without_start_is_ignored() {
        let end_only = dates("", "2026-12-05");
        assert!(!end_only.is_active());
        assert!(end_only.matches(&LEPTOS));
    }

    #[test]
    fn tags_match_any_selected() {
        let either = tags(&["leptos", "test"]);
        assert!(either.matches(&RUST));
        assert!(either.matches(&LEPTOS));
        assert!(!either.matches(&UNTAGGED));
    }

    #[test]
    fn date_and_tags_combine() {
        let both = Filter {
            tags: vec!["rust"],
            ..dates("2026-12-13", "")
        };
        assert!(!both.matches(&RUST));
        assert!(!both.matches(&LEPTOS));
    }

    #[test]
    fn counts_active_filters() {
        assert_eq!(Filter::default().active_count(), 0);
        let filter = Filter {
            tags: vec!["rust", "leptos"],
            ..dates("2026-12-05", "2026-12-13")
        };
        assert_eq!(filter.active_count(), 3);
    }

    #[test]
    fn short_date_labels() {
        let label = |start, end| dates(start, end).date_label();
        assert_eq!(label("", ""), None);
        assert_eq!(label("2026-12-05", "").as_deref(), Some("5 Dec 2026"));
        assert_eq!(
            label("2026-12-13", "2026-12-05").as_deref(),
            Some("5–13 Dec 2026")
        );
        assert_eq!(
            label("2026-11-28", "2026-12-05").as_deref(),
            Some("28 Nov – 5 Dec 2026")
        );
        assert_eq!(
            label("2026-12-28", "2027-01-03").as_deref(),
            Some("28 Dec 2026 – 3 Jan 2027")
        );
    }

    #[test]
    fn toggle_tag_adds_then_removes() {
        let mut filter = Filter::default();
        filter.toggle_tag("rust");
        assert!(filter.has_tag("rust") && filter.is_active());
        filter.toggle_tag("rust");
        assert!(!filter.has_tag("rust") && !filter.is_active());
    }

    #[test]
    fn counts_tags_alphabetically() {
        assert_eq!(
            all_tags(&[RUST, LEPTOS, post("2026-12-01", &["rust"])]),
            [("leptos", 1), ("rust", 2), ("test", 1)]
        );
    }

    #[test]
    fn tag_search_is_case_insensitive_substring() {
        assert!(tag_matches("webassembly", "ASSEM"));
        assert!(tag_matches("rust", "  "));
        assert!(!tag_matches("rust", "lep"));
    }
}
