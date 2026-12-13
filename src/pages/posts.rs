//! Posts page: every post, newest first, each expanding in place.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::components::post_card::PostCard;
use crate::posts::{self, POSTS};

/// `/posts`: all posts, collapsed. A link to `/posts#<slug>` opens with that
/// post expanded and scrolled into view.
#[component]
pub fn Posts() -> impl IntoView {
    let hash = use_location().hash.get_untracked();
    let linked = posts::find(hash.trim_start_matches('#')).map(|post| post.slug);

    // After the cards are on the page, bring the linked post into view.
    // `scroll-margin-top` on the card keeps it clear of the sticky banner.
    Effect::new(move |_| {
        if let Some(element) = linked.and_then(|slug| document().get_element_by_id(slug)) {
            element.scroll_into_view_with_bool(true);
        }
    });

    view! {
        <section class="column">
            <h1 class="page-title">"Posts"</h1>
            {if POSTS.is_empty() {
                view! {
                    <article class="card">
                        <p>"No posts yet. Check back soon."</p>
                    </article>
                }
                    .into_any()
            } else {
                POSTS
                    .iter()
                    .map(|post| view! { <PostCard post=post open=linked == Some(post.slug) /> })
                    .collect_view()
                    .into_any()
            }}
        </section>
    }
}
