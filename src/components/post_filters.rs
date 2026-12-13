//! Filter controls for the posts list, in three parts that share one
//! [`FilterState`], owned by the Posts page:
//!
//! - [`FilterButton`]: beside the page heading, opens and closes the panel
//!   and shows how many filters are on
//! - [`ActiveFilters`]: the filters that are on, as removable chips
//! - [`FilterPanel`]: the controls: date (a day on a calendar, or a range
//!   with a second calendar) and tags (checkboxes, narrowed by a search box)

use leptos::prelude::*;

use crate::components::calendar::Calendar;
use crate::post_filter::{Filter, all_tags, tag_matches};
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
}

/// Number of posts the filter lets through.
fn shown_count(filter: &Filter) -> usize {
    POSTS.iter().filter(|post| filter.matches(post)).count()
}

/// "Filter" button, with a badge counting the filters that are on.
#[component]
pub fn FilterButton(state: FilterState) -> impl IntoView {
    let FilterState { filter, open, .. } = state;
    let count = move || filter.with(Filter::active_count);
    let label = move || match count() {
        0 => "Filter posts".to_owned(),
        n => format!("Filter posts, {n} on"),
    };
    view! {
        <button
            type="button"
            class="filter-button"
            class:active=move || { count() > 0 }
            aria-expanded=move || open.get().to_string()
            aria-controls=PANEL_ID
            aria-label=label
            on:click=move |_| open.update(|open| *open = !*open)
        >
            // Funnel
            <svg class="filter-icon" viewBox="0 0 16 16" aria-hidden="true">
                <path d="M1.5 2.5h13l-5 6v5l-3-1.5v-3.5z" />
            </svg>
            "Filter"
            <span class="filter-count" hidden=move || count() == 0>
                {count}
            </span>
        </button>
    }
}

/// The filters that are on, as chips that remove themselves when clicked,
/// with how many posts are showing. Hidden when no filter is on.
#[component]
pub fn ActiveFilters(state: FilterState) -> impl IntoView {
    let filter = state.filter;
    let active = move || filter.with(Filter::is_active);
    let status = move || format!("Showing {} of {}", filter.with(shown_count), POSTS.len());
    // For screen readers. Always on the page (unlike the chips row, which
    // is hidden when no filter is on), so the first change is announced too.
    let announcement = move || {
        if active() {
            format!(
                "Showing {} of {} posts",
                filter.with(shown_count),
                POSTS.len()
            )
        } else {
            format!("Showing all {} posts", POSTS.len())
        }
    };
    let date_chip = move || {
        filter.with(Filter::date_label).map(|label| {
            view! {
                <li>
                    <button
                        type="button"
                        class="filter-chip"
                        aria-label=format!("Remove date filter {label}")
                        on:click=move |_| {
                            filter
                                .update(|filter| {
                                    filter.start.clear();
                                    filter.end.clear();
                                });
                        }
                    >
                        {label.clone()}
                        <span aria-hidden="true">"×"</span>
                    </button>
                </li>
            }
        })
    };
    let tag_chips = move || {
        filter
            .with(|filter| filter.tags.clone())
            .into_iter()
            .map(|tag| {
                view! {
                    <li>
                        <button
                            type="button"
                            class="filter-chip"
                            aria-label=format!("Remove tag filter {tag}")
                            on:click=move |_| filter.update(|filter| filter.toggle_tag(tag))
                        >
                            <span class="filter-tag-name">{tag}</span>
                            <span aria-hidden="true">"×"</span>
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <p class="visually-hidden" aria-live="polite">
            {announcement}
        </p>
        <div class="active-filters" hidden=move || !active()>
            <span class="active-filters-status">{status}</span>
            <ul class="filter-chips" aria-label="Active filters">
                {date_chip}
                {tag_chips}
            </ul>
            <button type="button" class="filter-clear-all" on:click=move |_| state.clear()>
                "Clear all"
            </button>
        </div>
    }
}

/// The filter controls, shown while the state is `open`.
#[component]
pub fn FilterPanel(state: FilterState) -> impl IntoView {
    let FilterState {
        filter,
        open,
        tag_search,
    } = state;
    let tags = all_tags(POSTS);
    // The calendar opens on the newest post's month.
    let newest = POSTS.first().map(|post| post.date).unwrap_or_default();

    // Date: pick a start day; "Add end date" opens a second calendar for a
    // range. Picking a day that's already picked unpicks it.
    let end_open = RwSignal::new(false);
    let start = Signal::derive(move || filter.with(|filter| filter.start.clone()));
    let end = Signal::derive(move || filter.with(|filter| filter.end.clone()));
    let range = Signal::derive(move || {
        filter.with(|filter| {
            filter
                .date_range()
                .map(|(first, last)| (first.to_owned(), last.to_owned()))
        })
    });
    let pick_start = Callback::new(move |date: String| {
        filter.update(|filter| {
            if filter.start == date {
                // Unpicking the start clears the range too.
                filter.start.clear();
                filter.end.clear();
            } else {
                filter.start = date;
            }
        });
    });
    // However the start date is cleared (here, a chip, Clear all), go back
    // to one calendar.
    Effect::new(move |_| {
        if start.with(String::is_empty) {
            end_open.set(false);
        }
    });
    let pick_end = Callback::new(move |date: String| {
        filter.update(|filter| {
            filter.end = if filter.end == date {
                String::new()
            } else {
                date
            };
        });
    });
    let toggle_end = move |_| {
        if end_open.get_untracked() {
            filter.update(|filter| filter.end.clear());
        }
        end_open.update(|open| *open = !*open);
    };
    let date_note = move || {
        filter.with(Filter::date_description).unwrap_or_else(|| {
            "Pick a day; add an end date for a range. Dotted days have posts.".to_owned()
        })
    };

    let tag_visible = move |tag: &'static str| {
        // A selected tag stays visible, so it can be unticked.
        tag_matches(tag, &tag_search.read()) || filter.with(|filter| filter.has_tag(tag))
    };
    let any_tag_visible = {
        let tags = tags.clone();
        move || tags.iter().any(|(tag, _)| tag_visible(tag))
    };

    view! {
        <div
            class="post-filters"
            id=PANEL_ID
            role="region"
            aria-label="Filter posts"
            hidden=move || !open.get()
        >
            <fieldset class="filter-group">
                <legend>"Date"</legend>
                <p class="filter-note" aria-live="polite">
                    {date_note}
                </p>
                <div class="filter-calendars">
                    <Calendar
                        label="Start date"
                        picked=start
                        range=range
                        open_at=newest.to_owned()
                        on_pick=pick_start
                    />
                    <Show when=move || end_open.get()>
                        <Calendar
                            label="End date"
                            picked=end
                            range=range
                            open_at=start.get_untracked()
                            on_pick=pick_end
                        />
                    </Show>
                </div>
                <Show when=move || start.with(|start| !start.is_empty())>
                    <button type="button" class="filter-end-toggle" on:click=toggle_end>
                        {move || {
                            if end_open.get() { "Remove end date" } else { "Add end date" }
                        }}
                    </button>
                </Show>
            </fieldset>

            <fieldset class="filter-group">
                <legend>"Tags"</legend>
                <input
                    type="search"
                    class="filter-tag-search"
                    placeholder="Search tags"
                    aria-label="Search tags"
                    prop:value=move || tag_search.get()
                    on:input=move |ev| tag_search.set(event_target_value(&ev))
                />
                <ul class="filter-tags">
                    {tags
                        .into_iter()
                        .map(|(tag, count)| {
                            view! {
                                <li hidden=move || !tag_visible(tag)>
                                    <label>
                                        <input
                                            type="checkbox"
                                            prop:checked=move || {
                                                filter.with(|filter| filter.has_tag(tag))
                                            }
                                            on:change=move |_| {
                                                filter.update(|filter| filter.toggle_tag(tag));
                                            }
                                        />
                                        <span class="filter-tag-name">{tag}</span>
                                        <span class="filter-tag-count">{count}</span>
                                    </label>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <p class="filter-note" hidden=any_tag_visible>
                    "No tags match."
                </p>
            </fieldset>

            <div class="filter-actions">
                <button
                    type="button"
                    disabled=move || !filter.with(Filter::is_active)
                    on:click=move |_| state.clear()
                >
                    "Clear filters"
                </button>
                <button type="button" on:click=move |_| open.set(false)>
                    "Done"
                </button>
            </div>
        </div>
    }
}
