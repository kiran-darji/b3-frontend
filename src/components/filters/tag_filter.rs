//! Tag filter: a checkbox per tag, narrowed by a search box.

use leptos::prelude::*;

use super::FilterState;
use crate::filter::{all_tags, tag_matches};
use crate::posts::POSTS;

/// A checkbox for every tag used by a post, with how many posts use it. The
/// search box narrows the list; ticked tags stay visible so they can be
/// unticked.
#[component]
pub fn TagFilter(state: FilterState) -> impl IntoView {
    let FilterState {
        filter, tag_search, ..
    } = state;
    let tags = all_tags(POSTS);
    let visible = move |tag: &'static str| {
        tag_matches(tag, &tag_search.read()) || filter.with(|filter| filter.has_tag(tag))
    };
    let any_visible = {
        let tags = tags.clone();
        move || tags.iter().any(|(tag, _)| visible(tag))
    };

    view! {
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
                            <li hidden=move || !visible(tag)>
                                <label class="tag">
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
            <p class="filter-note" hidden=any_visible>
                "No tags match."
            </p>
        </fieldset>
    }
}
