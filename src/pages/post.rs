//! A single post, at `/posts/<slug>`.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::components::post_meta::PostMeta;
use crate::pages::not_found::NotFound;
use crate::posts;

/// The post named by the `:slug` route parameter, or "Page not found".
#[component]
pub fn Post() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        match posts::find(&slug) {
            Some(post) => view! {
                <section class="column">
                    <article class="card post">
                        <h1>{post.title}</h1>
                        <PostMeta post=post />
                        // Rendered from the post's Markdown at build time (build.rs).
                        <div class="prose" inner_html=post.html></div>
                    </article>
                </section>
            }
            .into_any(),
            None => view! { <NotFound /> }.into_any(),
        }
    }
}
