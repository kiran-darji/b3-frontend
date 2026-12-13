//! A month calendar for picking a day. Some days can be marked with a dot
//! (the posts filter marks days with posts), and a picked range is shaded.

use std::collections::HashSet;
use std::time::Duration;

use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::dates::{Date, Month};

const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// One month at a time, with buttons to the previous and next month.
/// Clicking a day calls `on_pick` with it.
///
/// Keyboard: Tab reaches one day (the picked day, or the 1st); the arrow
/// keys move by a day or a week and Page Up / Page Down by a month, turning
/// the page as needed; Enter or Space picks.
#[component]
pub fn Calendar(
    /// Accessible name, e.g. "Start date".
    label: &'static str,
    /// The day this calendar has picked.
    picked: Signal<Option<Date>>,
    /// The whole picked range `(first, last)` to shade, across calendars.
    range: Signal<Option<(Date, Date)>>,
    /// The month to show first.
    open_at: Month,
    /// Days to mark with a dot.
    marked: StoredValue<HashSet<Date>>,
    /// What a mark means, added to a marked day's name for screen readers,
    /// e.g. "has posts".
    marked_means: &'static str,
    on_pick: Callback<Date>,
) -> impl IntoView {
    let month = RwSignal::new(open_at);
    // The one day Tab reaches; the arrow keys move it.
    let focus_day = RwSignal::new(
        picked
            .get_untracked()
            .filter(|picked| picked.month_of() == open_at)
            .unwrap_or(open_at.day(1)),
    );
    let grid = NodeRef::<html::Div>::new();

    // Show the month a day is in, make it the Tab stop, and optionally move
    // keyboard focus to it.
    let go_to = move |date: Date, focus: bool| {
        if date.month_of() != month.get_untracked() {
            month.set(date.month_of());
        }
        focus_day.set(date);
        if focus {
            // In the next task, once a new month's days are on the page.
            set_timeout(
                move || {
                    let selector = format!("[data-date=\"{}\"]", date.iso());
                    let button = grid
                        .get_untracked()
                        .and_then(|grid| grid.query_selector(&selector).ok())
                        .flatten();
                    if let Some(button) = button {
                        let _ = button.unchecked_into::<web_sys::HtmlElement>().focus();
                    }
                },
                Duration::ZERO,
            );
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        let current = focus_day.get_untracked();
        let next = match ev.key().as_str() {
            "ArrowLeft" => current.add_days(-1),
            "ArrowRight" => current.add_days(1),
            "ArrowUp" => current.add_days(-7),
            "ArrowDown" => current.add_days(7),
            "PageUp" => current.add_months(-1),
            "PageDown" => current.add_months(1),
            _ => return,
        };
        ev.prevent_default();
        go_to(next, true);
    };
    let turn_page = move |months: i32| go_to(focus_day.get_untracked().add_months(months), false);

    let days = move || {
        let shown = month.get();
        let blanks = (0..shown.first_weekday())
            .map(|_| view! { <span class="calendar-blank"></span> })
            .collect_view();
        let days = (1..=shown.days())
            .map(|day| {
                let date = shown.day(day);
                let is_marked = marked.with_value(|marked| marked.contains(&date));
                let name = if is_marked {
                    format!("{date}, {marked_means}")
                } else {
                    date.to_string()
                };
                let is_picked = move || picked.get() == Some(date);
                let in_range = move || {
                    range
                        .get()
                        .is_some_and(|(first, last)| (first..=last).contains(&date))
                };
                let range_end = move || {
                    range
                        .get()
                        .is_some_and(|(first, last)| date == first || date == last)
                };
                view! {
                    <button
                        type="button"
                        class="calendar-day"
                        class:marked=is_marked
                        class:picked=is_picked
                        class:in-range=in_range
                        class:range-end=range_end
                        aria-label=name
                        aria-pressed=move || is_picked().to_string()
                        tabindex=move || if focus_day.get() == date { "0" } else { "-1" }
                        data-date=date.iso()
                        on:click=move |_| {
                            focus_day.set(date);
                            on_pick.run(date);
                        }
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
                    on:click=move |_| turn_page(-1)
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
                    on:click=move |_| turn_page(1)
                >
                    "›"
                </button>
            </div>
            <div class="calendar-grid" node_ref=grid on:keydown=on_key>
                {WEEKDAYS
                    .into_iter()
                    .map(|day| {
                        view! {
                            <span class="calendar-weekday" aria-hidden="true">
                                {day}
                            </span>
                        }
                    })
                    .collect_view()}
                {days}
            </div>
        </div>
    }
}
