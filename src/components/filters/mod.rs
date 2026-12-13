//! Filter controls for the posts list. They share one [`FilterState`],
//! owned by the Posts page:
//!
//! - [`FilterButton`]: beside the page heading, opens and closes the panel
//!   and shows how many filters are on
//! - [`ActiveFilters`]: the filters that are on, as removable chips
//! - [`FilterPanel`]: the controls, a [`DateFilter`] and a [`TagFilter`]
//!
//! The filtering itself is in `crate::filter`.

mod button;
mod chips;
mod date_filter;
mod panel;
mod tag_filter;

use leptos::prelude::*;

pub use button::FilterButton;
pub use chips::ActiveFilters;
pub use date_filter::DateFilter;
pub use panel::FilterPanel;
pub use tag_filter::TagFilter;

use crate::filter::Filter;
use crate::posts::POSTS;

/// `id` of the panel, for the button's `aria-controls`. An underscore can't
/// appear in a slug, so it can't clash with an id made from one.
const PANEL_ID: &str = "filter_panel";

/// What the filter controls share.
#[derive(Clone, Copy)]
pub struct FilterState {
    /// The filters that are on; the posts list reads this.
    pub filter: RwSignal<Filter>,
    /// Whether the panel is showing.
    pub open: RwSignal<bool>,
    /// Text in the tag search box. It only narrows the tag list in the
    /// panel; it isn't a filter itself.
    pub tag_search: RwSignal<String>,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            filter: RwSignal::new(Filter::default()),
            open: RwSignal::new(false),
            tag_search: RwSignal::new(String::new()),
        }
    }
}

impl FilterState {
    /// Turn every filter off and empty the tag search.
    pub fn clear(self) {
        self.filter.set(Filter::default());
        self.tag_search.set(String::new());
    }

    /// Whether the filters let `post` through (reactive).
    #[must_use]
    pub fn shows(self, post: &crate::posts::Post) -> bool {
        self.filter.with(|filter| filter.matches(post))
    }

    /// How many posts the filters let through (reactive).
    #[must_use]
    pub fn shown_count(self) -> usize {
        POSTS.iter().filter(|post| self.shows(post)).count()
    }
}
