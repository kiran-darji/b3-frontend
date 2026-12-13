//! Posts page: every post, newest first, each expanding in place.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::components::post_card::PostCard;
use crate::components::post_filters::{ActiveFilters, FilterButton, FilterPanel};
use crate::post_filter::Filter;
use crate::posts::{self, POSTS};

/// `/posts`: all posts, collapsed, with filters by date and tag. A link to
/// `/posts#<slug>` opens with that post expanded and scrolled into view.
#[component]
pub fn Posts() -> impl IntoView {
    let hash = use_location().hash.get_untracked();
    let linked = posts::find(hash.trim_start_matches('#')).map(|post| post.slug);
    let filter = RwSignal::new(Filter::default());
    let filters_open = RwSignal::new(false);
    let none_shown = move || filter.with(|filter| !POSTS.iter().any(|post| filter.matches(post)));

    // After the cards are on the page, bring the linked post into view.
    // `scroll-margin-top` on the card keeps it clear of the sticky banner.
    Effect::new(move |_| {
        if let Some(element) = linked.and_then(|slug| document().get_element_by_id(slug)) {
            element.scroll_into_view_with_bool(true);
        }
    });

    view! {
        <section class="column">
            {if POSTS.is_empty() {
                view! {
                    <h1 class="page-title">"Posts"</h1>
                    <article class="card">
                        <p>"No posts yet. Check back soon."</p>
                    </article>
                }
                    .into_any()
            } else {
                view! {
                    // Heading with the Filter button, then the chips and the
                    // panel, kept close together rather than spaced like posts.
                    <div class="posts-controls">
                        <div class="posts-header">
                            <h1 class="page-title">"Posts"</h1>
                            <FilterButton filter=filter open=filters_open />
                        </div>
                        <ActiveFilters filter=filter />
                        <FilterPanel filter=filter open=filters_open />
                    </div>
                    {POSTS
                        .iter()
                        .map(|post| {
                            let shown = Signal::derive(move || {
                                filter.with(|filter| filter.matches(post))
                            });
                            view! {
                                <PostCard post=post open=linked == Some(post.slug) shown=shown />
                            }
                        })
                        .collect_view()}
                    <article class="card posts-none" hidden=move || !none_shown()>
                        <p>"No posts match these filters."</p>
                    </article>
                }
                    .into_any()
            }}
        </section>
    }
}
