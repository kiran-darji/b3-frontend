//! A post in the posts list: title, details and summary, expanding in place
//! to show the full post. Expanding pushes the posts below it down.

use leptos::prelude::*;

use crate::components::post_meta::PostMeta;
use crate::posts::Post;

/// `id` of a post's card: `post_<slug>`.
///
/// Deliberately not the bare slug, which is what `/posts#<slug>` names: the
/// router scrolls to any element whose id matches the `#` after every
/// navigation, so a matching id would make the page jump each time a post
/// is toggled. The Posts page does that scroll itself, only when a link is
/// followed. An underscore can't appear in a slug, so it can't clash with
/// another id either.
#[must_use]
pub fn card_id(slug: &str) -> String {
    format!("post_{slug}")
}

/// Expandable post card. Clicking anywhere on the header toggles the body.
///
/// - `open`: start expanded
/// - `open_request`: expand when this names the post (following a link)
/// - `on_toggle`: told `(slug, opening)` when the reader toggles it
/// - `shown`: hides the card (filtered out) without removing it, so an
///   open post stays open
///
/// The body's HTML, images included, is only added to the page the first
/// time the post is opened, so collapsed posts cost nothing to load. After
/// that it stays (hidden and `inert` while collapsed) so it can animate.
#[component]
pub fn PostCard(
    post: &'static Post,
    #[prop(optional)] open: bool,
    open_request: RwSignal<Option<&'static str>>,
    on_toggle: Callback<(&'static str, bool)>,
    #[prop(into)] shown: Signal<bool>,
) -> impl IntoView {
    let (is_open, set_open) = signal(open);
    let (rendered, set_rendered) = signal(open);

    Effect::new(move |_| {
        if open_request.get() == Some(post.slug) {
            set_rendered.set(true);
            set_open.set(true);
        }
    });
    let id = card_id(post.slug);
    let body_id = format!("{id}_body");

    let toggle = move |_| {
        let opening = !is_open.get_untracked();
        set_open.set(opening);
        if opening {
            set_rendered.set(true);
        }
        on_toggle.run((post.slug, opening));
    };

    view! {
        <article class="card post-card" id=id class:open=is_open hidden=move || !shown.get()>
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
