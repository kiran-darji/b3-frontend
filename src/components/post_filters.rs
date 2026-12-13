//! Filter controls for the posts list: date (a day on a calendar, or a range
//! with a second calendar) and tags (checkboxes, narrowed by a search box).
//! Collapsed by default.

use leptos::prelude::*;

use crate::components::calendar::Calendar;
use crate::post_filter::{Filter, all_tags, tag_matches};
use crate::posts::POSTS;

/// Filter panel. Writes to `filter`; the posts list reads it.
#[component]
pub fn PostFilters(filter: RwSignal<Filter>) -> impl IntoView {
    let tags = all_tags(POSTS);
    let tag_search = RwSignal::new(String::new());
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
        if start.with_untracked(String::is_empty) {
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

    let shown = move || {
        POSTS
            .iter()
            .filter(|post| filter.with(|f| f.matches(post)))
            .count()
    };
    let status = move || {
        filter
            .with(Filter::is_active)
            .then(|| format!("Showing {} of {}", shown(), POSTS.len()))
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
        <details class="card post-filters">
            <summary>
                <span class="post-filters-title">"Filter posts"</span>
                <span class="post-filters-status" aria-live="polite">
                    {status}
                </span>
            </summary>
            <div class="post-filters-body">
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
                        on:click=move |_| {
                            filter.set(Filter::default());
                            tag_search.set(String::new());
                            end_open.set(false);
                        }
                    >
                        "Clear filters"
                    </button>
                </div>
            </div>
        </details>
    }
}
