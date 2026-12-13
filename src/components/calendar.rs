//! A month calendar for picking a day. Days with posts are marked, and a
//! picked range is shaded.

use std::collections::HashSet;
use std::time::Duration;

use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::calendar::{Month, add_days, add_months};
use crate::posts::{POSTS, format_date};

const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// One month at a time, with buttons to the previous and next month.
/// Clicking a day calls `on_pick` with its ISO date.
///
/// Keyboard: Tab reaches one day (the picked day, or the 1st); the arrow
/// keys move by a day or a week and Page Up / Page Down by a month, turning
/// the page as needed; Enter or Space picks.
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
    let first_month = Month::of(&open_at).unwrap_or(fallback);
    let month = RwSignal::new(first_month);
    // The one day Tab reaches; the arrow keys move it.
    let focus_day = RwSignal::new({
        let picked = picked.get_untracked();
        if Month::of(&picked) == Some(first_month) {
            picked
        } else {
            first_month.date(1)
        }
    });
    let grid = NodeRef::<html::Div>::new();

    // Show the month a date is in, make it the Tab stop, and optionally
    // move keyboard focus to it.
    let go_to = move |date: String, focus: bool| {
        if let Some(target) = Month::of(&date)
            && target != month.get_untracked()
        {
            month.set(target);
        }
        focus_day.set(date.clone());
        if focus {
            // In the next task, once a new month's days are on the page.
            set_timeout(
                move || {
                    let button = grid
                        .get_untracked()
                        .and_then(|grid| {
                            grid.query_selector(&format!("[data-date=\"{date}\"]")).ok()
                        })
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
            "ArrowLeft" => add_days(&current, -1),
            "ArrowRight" => add_days(&current, 1),
            "ArrowUp" => add_days(&current, -7),
            "ArrowDown" => add_days(&current, 7),
            "PageUp" => add_months(&current, -1),
            "PageDown" => add_months(&current, 1),
            _ => return,
        };
        ev.prevent_default();
        if let Some(next) = next {
            go_to(next, true);
        }
    };
    let turn_page = move |months: i32| {
        if let Some(date) = add_months(&focus_day.get_untracked(), months) {
            go_to(date, false);
        }
    };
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
                let tab_stop = {
                    let date = date.clone();
                    move || {
                        if focus_day.with(|focus| *focus == date) {
                            "0"
                        } else {
                            "-1"
                        }
                    }
                };
                let data_date = date.clone();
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
                        tabindex=tab_stop
                        data-date=data_date
                        on:click=move |_| {
                            focus_day.set(date.clone());
                            on_pick.run(date.clone());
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
