//! A post in the posts list: title, details and summary, expanding in place
//! to show the full post. Expanding pushes the posts below it down.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;

use crate::components::post_meta::PostMeta;
use crate::posts::Post;

/// Expandable post card, with the post's slug as its `id` so `/posts#<slug>`
/// can find it. Clicking anywhere on the header toggles the body. `shown`
/// hides the card (filtered out) without removing it, so it stays open.
///
/// The body's HTML, images included, is only added to the page the first
/// time the post is opened, so collapsed posts cost nothing to load. After
/// that it stays (hidden and `inert` while collapsed) so it can animate.
#[component]
pub fn PostCard(
    post: &'static Post,
    #[prop(optional)] open: bool,
    #[prop(into)] shown: Signal<bool>,
) -> impl IntoView {
    let (is_open, set_open) = signal(open);
    let (rendered, set_rendered) = signal(open);
    let body_id = format!("{}-body", post.slug);

    let toggle = move |_| {
        let opening = !is_open.get_untracked();
        set_open.set(opening);
        if opening {
            set_rendered.set(true);
        }
        update_address(post.slug, opening);
    };

    view! {
        <article class="card post-card" id=post.slug class:open=is_open hidden=move || !shown.get()>
            <header class="post-card-header">
                <h2>
                    <button
                        type="button"
                        aria-expanded=move || is_open.get().to_string()
                        aria-controls=body_id.clone()
                        on:click=toggle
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
                    {move || {
                        rendered
                            .get()
                            .then(|| {
                                // Rendered from the post's Markdown at build time (build.rs).
                                view! { <div class="prose" inner_html=post.html></div> }
                            })
                    }}
                </div>
            </div>
        </article>
    }
}

/// Keep the address in step with the open post: opening sets `#<slug>`, so
/// the address can be copied as a link to the post; closing the post named
/// in the address removes the `#`. Uses `replaceState`, so it doesn't add
/// browser history entries or trigger a page change.
fn update_address(slug: &str, opening: bool) {
    let window = window();
    let location = window.location();
    let url = if opening {
        format!("#{slug}")
    } else if location.hash().is_ok_and(|hash| hash == format!("#{slug}")) {
        location.pathname().unwrap_or_default()
    } else {
        return;
    };
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
    }
}
