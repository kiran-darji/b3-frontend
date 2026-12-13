//! Posts page: every post, newest first.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::post_meta::PostMeta;
use crate::posts::POSTS;

/// List of all posts as cards: title (linking to the post), details and summary.
#[component]
pub fn Posts() -> impl IntoView {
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
                    .map(|post| {
                        view! {
                            <article class="card post-summary">
                                <h2>
                                    <A href=format!("/posts/{}", post.slug)>{post.title}</A>
                                </h2>
                                <PostMeta post=post />
                                <p>{post.summary}</p>
                            </article>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </section>
    }
}
