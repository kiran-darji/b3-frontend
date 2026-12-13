//! The "Filter" button beside the Posts heading.

use leptos::prelude::*;

use super::{FilterState, PANEL_ID};
use crate::filter::Filter;

/// Opens and closes the filter panel, with a badge counting the filters
/// that are on.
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
            class="pill-button filter-button"
            class:active=move || { count() > 0 }
            aria-expanded=move || open.get().to_string()
            aria-controls=PANEL_ID
            aria-label=label
            on:click=move |_| open.update(|open| *open = !*open)
        >
            // Funnel
            <svg class="pill-icon" viewBox="0 0 16 16" aria-hidden="true">
                <path d="M1.5 2.5h13l-5 6v5l-3-1.5v-3.5z" />
            </svg>
            "Filter"
            <span class="filter-count" hidden=move || count() == 0>
                {count}
            </span>
        </button>
    }
}
