//! A month calendar for picking a day. Days with posts are marked, and a
//! picked range is shaded.

use std::collections::HashSet;

use leptos::prelude::*;

use crate::calendar::Month;
use crate::posts::{POSTS, format_date};

const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// One month at a time, with buttons to the previous and next month.
/// Clicking a day calls `on_pick` with its ISO date.
#[component]
pub fn Calendar(
    /// Accessible name, e.g. "Start date".
    label: &'static str,
    /// The day this calendar has picked (ISO), or empty.
    picked: Signal<String>,
    /// The whole picked range `(first, last)` to shade, across calendars.
    range: Signal<Option<(String, String)>>,
    /// Date whose month to show first.
    open_at: String,
    on_pick: Callback<String>,
) -> impl IntoView {
    let fallback = Month {
        year: 2026,
        month: 1,
    };
    let month = RwSignal::new(Month::of(&open_at).unwrap_or(fallback));
    let post_dates: HashSet<&'static str> = POSTS.iter().map(|post| post.date).collect();

    let days = move || {
        let shown = month.get();
        let blanks = (0..shown.first_weekday())
            .map(|_| view! { <span class="calendar-blank"></span> })
            .collect_view();
        let days = (1..=shown.days())
            .map(|day| {
                let date = shown.date(day);
                let has_posts = post_dates.contains(date.as_str());
                let name = format!(
                    "{}{}",
                    format_date(&date),
                    if has_posts { ", has posts" } else { "" },
                );
                let is_picked = {
                    let date = date.clone();
                    move || picked.with(|picked| *picked == date)
                };
                let (in_range, range_end) = {
                    let (a, b) = (date.clone(), date.clone());
                    (
                        move || {
                            range.with(|range| {
                                range.as_ref().is_some_and(|(first, last)| {
                                    first.as_str() <= a.as_str() && a.as_str() <= last.as_str()
                                })
                            })
                        },
                        move || {
                            range.with(|range| {
                                range
                                    .as_ref()
                                    .is_some_and(|(first, last)| *first == b || *last == b)
                            })
                        },
                    )
                };
                let pressed = is_picked.clone();
                view! {
                    <button
                        type="button"
                        class="calendar-day"
                        class:has-posts=has_posts
                        class:picked=is_picked
                        class:in-range=in_range
                        class:range-end=range_end
                        aria-label=name
                        aria-pressed=move || pressed().to_string()
                        on:click=move |_| on_pick.run(date.clone())
                    >
                        {day}
                    </button>
                }
            })
            .collect_view();
        (blanks, days)
    };

    view! {
        <div class="calendar" role="group" aria-label=label>
            <div class="calendar-header">
                <button
                    type="button"
                    class="calendar-nav"
                    aria-label="Previous month"
                    on:click=move |_| month.update(|month| *month = month.previous())
                >
                    "‹"
                </button>
                <span class="calendar-month" aria-live="polite">
                    {move || month.get().label()}
                </span>
                <button
                    type="button"
                    class="calendar-nav"
                    aria-label="Next month"
                    on:click=move |_| month.update(|month| *month = month.next())
                >
                    "›"
                </button>
            </div>
            <div class="calendar-grid">
                {WEEKDAYS
                    .into_iter()
                    .map(|day| {
                        view! {
                            <span class="calendar-weekday" aria-hidden="true">
                                {day}
                            </span>
                        }
                    })
                    .collect_view()} {days}
            </div>
        </div>
    }
}
