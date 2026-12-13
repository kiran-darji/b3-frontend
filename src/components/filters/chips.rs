//! The filters that are on, shown under the Posts heading.

use leptos::prelude::*;

use super::FilterState;
use crate::filter::Filter;
use crate::posts::POSTS;

/// A chip for each filter that's on (clicking one removes it), with how
/// many posts are showing and "Clear all". Hidden when no filter is on.
#[component]
pub fn ActiveFilters(state: FilterState) -> impl IntoView {
    let filter = state.filter;
    let active = Memo::new(move |_| filter.with(Filter::is_active));
    let shown = Memo::new(move |_| state.shown_count());
    let total = POSTS.len();
    let status = move || format!("Showing {} of {total}", shown.get());
    // For screen readers. Always on the page (unlike the chips row, which
    // is hidden when no filter is on), so the first change is announced too.
    let announcement = move || {
        if active.get() {
            format!("Showing {} of {total} posts", shown.get())
        } else {
            format!("Showing all {total} posts")
        }
    };
    let date_chip = move || {
        filter.with(Filter::date_label).map(|label| {
            view! {
                <li>
                    <Chip
                        label=format!("Remove date filter {label}")
                        on_remove=move || filter.update(Filter::clear_dates)
                    >
                        {label.clone()}
                    </Chip>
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
                        <Chip
                            label=format!("Remove tag filter {tag}")
                            on_remove=move || filter.update(|filter| filter.toggle_tag(tag))
                        >
                            <span class="filter-tag-name">{tag}</span>
                        </Chip>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <p class="visually-hidden" aria-live="polite">
            {announcement}
        </p>
        <div class="active-filters" hidden=move || !active.get()>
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

/// One removable chip: its content, then "×".
#[component]
fn Chip(
    /// Accessible name, saying what clicking removes.
    label: String,
    on_remove: impl Fn() + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="tag filter-chip"
            aria-label=label
            on:click=move |_| on_remove()
        >
            {children()}
            <span aria-hidden="true">"×"</span>
        </button>
    }
}
