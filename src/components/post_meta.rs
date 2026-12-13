//! Date, tags and draft marker shown with a post, in the list and on the
//! post page.

use leptos::prelude::*;

use crate::posts::{Post, format_date};

/// One line of post details: date, then tags, then "Draft" for drafts.
#[component]
pub fn PostMeta(post: &'static Post) -> impl IntoView {
    view! {
        <p class="post-meta">
            <time datetime=post.date>{format_date(post.date)}</time>
            {post
                .tags
                .iter()
                .map(|tag| view! { <span class="post-tag">{*tag}</span> })
                .collect_view()}
            {post.draft.then(|| view! { <span class="post-draft">"Draft"</span> })}
        </p>
    }
}
