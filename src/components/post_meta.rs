//! Date, tags and draft marker shown with a post, in the list and on the
//! post page.

use leptos::prelude::*;

use crate::posts::Post;

/// One line of post details: date, then tags, then "Draft" for drafts.
#[component]
pub fn PostMeta(post: &'static Post) -> impl IntoView {
    view! {
        <p class="post-meta">
            <time datetime=post.date.iso()>{post.date.to_string()}</time>
            {post
                .tags
                .iter()
                .map(|tag| view! { <span class="post-tag">{*tag}</span> })
                .collect_view()}
            {post.draft.then(|| view! { <span class="tag draft-badge">"Draft"</span> })}
        </p>
    }
}
