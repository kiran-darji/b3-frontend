//! `/posts/<slug>`: the posts list with that post already expanded, so links
//! to a single post still work.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::pages::not_found::NotFound;
use crate::pages::posts::PostList;
use crate::posts;

/// The posts list with the `:slug` post expanded, or "Page not found".
#[component]
pub fn Post() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        match posts::find(&slug) {
            Some(post) => view! { <PostList open=post.slug /> }.into_any(),
            None => view! { <NotFound /> }.into_any(),
        }
    }
}
