//! Filtering the posts list by date and tags. Plain logic, kept apart from
//! the controls (`components::filters`) so it can be tested.

use std::collections::BTreeMap;

use crate::dates::{Date, short_range};
use crate::posts::Post;

/// The current filter. The default shows every post.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Days picked on the calendars. `start` alone means that one day; with
    /// `end` too it's a range, including both days, whichever way round they
    /// were picked. `end` without `start` is ignored.
    pub start: Option<Date>,
    pub end: Option<Date>,
    /// Selected tags: a post matches if it has any of them.
    pub tags: Vec<&'static str>,
}

impl Filter {
    /// Whether anything is being filtered out.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.start.is_some() || !self.tags.is_empty()
    }

    /// How many filters are on: the date counts as one, plus each tag.
    #[must_use]
    pub fn active_count(&self) -> usize {
        usize::from(self.start.is_some()) + self.tags.len()
    }

    #[must_use]
    pub fn matches(&self, post: &Post) -> bool {
        self.matches_date(post.date) && self.matches_tags(post.tags)
    }

    /// The picked days as `(earliest, latest)`; both the same for a single
    /// day. `None` if no day is picked.
    #[must_use]
    pub fn date_range(&self) -> Option<(Date, Date)> {
        let start = self.start?;
        let end = self.end.unwrap_or(start);
        Some((start.min(end), start.max(end)))
    }

    /// Turn the date filter off.
    pub fn clear_dates(&mut self) {
        self.start = None;
        self.end = None;
    }

    /// The date filter in words, e.g. "From 5 December 2026 to 13 December
    /// 2026"; `None` if no date is picked.
    #[must_use]
    pub fn date_description(&self) -> Option<String> {
        self.date_range().map(|(first, last)| {
            if first == last {
                format!("On {first}")
            } else {
                format!("From {first} to {last}")
            }
        })
    }

    /// The date filter, short, for its chip: e.g. "5–13 Dec 2026".
    #[must_use]
    pub fn date_label(&self) -> Option<String> {
        self.date_range()
            .map(|(first, last)| short_range(first, last))
    }

    fn matches_date(&self, date: Date) -> bool {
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

    const fn post(date: Date, tags: &'static [&'static str]) -> Post {
        Post {
            slug: "slug",
            title: "Title",
            date,
            summary: "",
            tags,
            draft: false,
            html: "",
            tabs: &[],
        }
    }

    const DEC_5: Date = Date::new(2026, 12, 5);
    const DEC_13: Date = Date::new(2026, 12, 13);
    const NOV_28: Date = Date::new(2026, 11, 28);

    const RUST: Post = post(DEC_5, &["rust", "test"]);
    const LEPTOS: Post = post(DEC_13, &["leptos"]);
    const UNTAGGED: Post = post(NOV_28, &[]);

    fn dates(start: Option<Date>, end: Option<Date>) -> Filter {
        Filter {
            start,
            end,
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
        let day = dates(Some(DEC_5), None);
        assert!(day.is_active());
        assert!(day.matches(&RUST));
        assert!(!day.matches(&LEPTOS));
        assert_eq!(
            day.date_description().as_deref(),
            Some("On 5 December 2026")
        );
        assert_eq!(day.date_label().as_deref(), Some("5 Dec 2026"));
    }

    #[test]
    fn range_includes_both_days() {
        let range = dates(Some(DEC_5), Some(DEC_13));
        assert!(range.matches(&RUST));
        assert!(range.matches(&LEPTOS));
        assert!(!range.matches(&UNTAGGED));
        assert_eq!(
            range.date_description().as_deref(),
            Some("From 5 December 2026 to 13 December 2026")
        );
        assert_eq!(range.date_label().as_deref(), Some("5–13 Dec 2026"));
    }

    #[test]
    fn range_picked_backwards_is_put_in_order() {
        let backwards = dates(Some(DEC_13), Some(DEC_5));
        assert_eq!(backwards.date_range(), Some((DEC_5, DEC_13)));
        assert!(backwards.matches(&RUST) && !backwards.matches(&UNTAGGED));
    }

    #[test]
    fn end_without_start_is_ignored() {
        let end_only = dates(None, Some(DEC_5));
        assert!(!end_only.is_active());
        assert!(end_only.matches(&LEPTOS));
    }

    #[test]
    fn clear_dates_turns_the_date_filter_off() {
        let mut filter = dates(Some(DEC_5), Some(DEC_13));
        filter.clear_dates();
        assert_eq!(filter, Filter::default());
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
            ..dates(Some(DEC_13), None)
        };
        assert!(!both.matches(&RUST));
        assert!(!both.matches(&LEPTOS));
    }

    #[test]
    fn counts_active_filters() {
        assert_eq!(Filter::default().active_count(), 0);
        let filter = Filter {
            tags: vec!["rust", "leptos"],
            ..dates(Some(DEC_5), Some(DEC_13))
        };
        assert_eq!(filter.active_count(), 3);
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
            all_tags(&[RUST, LEPTOS, post(NOV_28, &["rust"])]),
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
