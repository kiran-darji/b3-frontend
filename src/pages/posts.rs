//! Posts page: every post, newest first, each expanding in place.

use leptos::prelude::*;

use crate::components::post_card::PostCard;
use crate::posts::POSTS;

/// `/posts`: all posts, collapsed.
#[component]
pub fn Posts() -> impl IntoView {
    view! { <PostList /> }
}

/// The list of post cards. `open` names a post to start expanded, for links
/// to a single post (`/posts/<slug>`).
#[component]
pub fn PostList(#[prop(optional)] open: Option<&'static str>) -> impl IntoView {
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
                    .map(|post| view! { <PostCard post=post open=open == Some(post.slug) /> })
                    .collect_view()
                    .into_any()
            }}
        </section>
    }
}
