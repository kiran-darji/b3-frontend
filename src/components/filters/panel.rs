//! The filter panel, opened by the Filter button.

use leptos::prelude::*;

use super::{DateFilter, FilterState, PANEL_ID, TagFilter};
use crate::filter::Filter;

/// The date and tag filters, shown while the state is `open`.
#[component]
pub fn FilterPanel(state: FilterState) -> impl IntoView {
    let FilterState { filter, open, .. } = state;
    view! {
        <div
            class="panel filter-panel"
            id=PANEL_ID
            role="region"
            aria-label="Filter posts"
            hidden=move || !open.get()
        >
            <DateFilter filter=filter />
            <TagFilter state=state />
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
