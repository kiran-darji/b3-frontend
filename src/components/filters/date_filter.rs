//! Date filter: a day on a calendar, or a range with a second calendar.

use std::collections::HashSet;

use leptos::prelude::*;

use crate::components::calendar::Calendar;
use crate::dates::Date;
use crate::filter::Filter;
use crate::posts::POSTS;

/// Pick a day on the calendar; "Add end date" opens a second calendar for
/// a range. Picking a day that's already picked unpicks it, and unpicking
/// the start clears the range.
#[component]
pub fn DateFilter(filter: RwSignal<Filter>) -> impl IntoView {
    // The calendar opens on the newest post's month (there's always a post:
    // the filters only show when there are posts).
    let newest = POSTS
        .first()
        .map_or(Date::new(2026, 1, 1), |post| post.date);
    // Days with posts get a dot on the calendars.
    let post_days = StoredValue::new(POSTS.iter().map(|post| post.date).collect::<HashSet<_>>());
    let end_open = RwSignal::new(false);
    let start = Signal::derive(move || filter.with(|filter| filter.start));
    let end = Signal::derive(move || filter.with(|filter| filter.end));
    let range = Signal::derive(move || filter.with(Filter::date_range));

    let pick_start = Callback::new(move |date: Date| {
        filter.update(|filter| {
            if filter.start == Some(date) {
                filter.clear_dates();
            } else {
                filter.start = Some(date);
            }
        });
    });
    let pick_end = Callback::new(move |date: Date| {
        filter.update(|filter| {
            filter.end = (filter.end != Some(date)).then_some(date);
        });
    });
    // However the start is cleared (here, a chip, Clear all), go back to
    // one calendar.
    Effect::new(move |_| {
        if start.get().is_none() {
            end_open.set(false);
        }
    });
    let toggle_end = move |_| {
        if end_open.get_untracked() {
            filter.update(|filter| filter.end = None);
        }
        end_open.update(|open| *open = !*open);
    };
    let note = move || {
        filter.with(Filter::date_description).unwrap_or_else(|| {
            "Pick a day; add an end date for a range. Dotted days have posts.".to_owned()
        })
    };

    view! {
        <fieldset class="filter-group">
            <legend>"Date"</legend>
            <p class="filter-note" aria-live="polite">
                {note}
            </p>
            <div class="filter-calendars">
                <Calendar
                    label="Start date"
                    picked=start
                    range=range
                    open_at=newest.month_of()
                    marked=post_days
                    marked_means="has posts"
                    on_pick=pick_start
                />
                <Show when=move || end_open.get()>
                    <Calendar
                        label="End date"
                        picked=end
                        range=range
                        open_at=start.get_untracked().unwrap_or(newest).month_of()
                        marked=post_days
                        marked_means="has posts"
                        on_pick=pick_end
                    />
                </Show>
            </div>
            <Show when=move || start.get().is_some()>
                <button type="button" class="filter-end-toggle" on:click=toggle_end>
                    {move || if end_open.get() { "Remove end date" } else { "Add end date" }}
                </button>
            </Show>
        </fieldset>
    }
}
