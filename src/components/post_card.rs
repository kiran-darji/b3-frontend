//! A post in the posts list: title, details and summary, expanding in place
//! to show the full post. Expanding pushes the posts below it down.

use leptos::prelude::*;

use crate::components::post_meta::PostMeta;
use crate::posts::Post;

/// Expandable post card. Clicking anywhere on the header toggles the body.
/// The body stays in the page when collapsed (so it can animate open), but is
/// `inert`, so it can't be focused or read out until expanded.
#[component]
pub fn PostCard(post: &'static Post, #[prop(optional)] open: bool) -> impl IntoView {
    let (is_open, set_open) = signal(open);
    let body_id = format!("post-{}", post.slug);

    view! {
        <article class="card post-card" class:open=is_open>
            <header class="post-card-header">
                <h2>
                    <button
                        type="button"
                        aria-expanded=move || is_open.get().to_string()
                        aria-controls=body_id.clone()
                        on:click=move |_| set_open.update(|open| *open = !*open)
                    >
                        <span class="post-toggle-icon" aria-hidden="true"></span>
                        {post.title}
                    </button>
                </h2>
                <PostMeta post=post />
                <p class="post-card-summary">{post.summary}</p>
            </header>
            <div class="post-body" id=body_id inert=move || !is_open.get()>
                <div class="post-body-inner">
                    // Rendered from the post's Markdown at build time (build.rs).
                    <div class="prose" inner_html=post.html></div>
                </div>
            </div>
        </article>
    }
}
