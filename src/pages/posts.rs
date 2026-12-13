//! Posts page: every post, newest first, each expanding in place.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_location, use_navigate};

use crate::components::post_card::{PostCard, card_id};
use crate::components::post_filters::{ActiveFilters, FilterButton, FilterPanel, FilterState};
use crate::posts::{self, POSTS};

/// `/posts`: all posts, collapsed, with filters by date and tag.
///
/// The address follows the open post: expanding one sets `/posts#<slug>`
/// (so the address is a link to it) and collapsing it removes the `#`.
/// Going to `/posts#<slug>`, from anywhere including a link on this page,
/// expands that post and scrolls to it.
#[component]
pub fn Posts() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let filters = FilterState::default();
    let filter = filters.filter;
    let none_shown = move || filter.with(|filter| !POSTS.iter().any(|post| filter.matches(post)));

    // The post named in the address when the page loads starts open, so it
    // doesn't animate open.
    let initial = slug_in(&location.hash.get_untracked());
    // Asks a card to open: set by following a link to it.
    let open_request = RwSignal::new(None::<&'static str>);
    // The slug (or "") a card last put in the address itself, so that change
    // doesn't scroll the page.
    let own_change = StoredValue::new(None::<String>);

    Effect::new(move |_| {
        let hash = location.hash.get();
        let wanted = hash.trim_start_matches('#');
        if own_change
            .try_update_value(Option::take)
            .flatten()
            .as_deref()
            == Some(wanted)
        {
            return;
        }
        let Some(post) = posts::find(wanted) else {
            return;
        };
        // Make sure the filters aren't hiding it.
        if !filter.with_untracked(|filter| filter.matches(post)) {
            filters.clear();
        }
        open_request.set(Some(post.slug));
        // Scroll to it in the next task: after the router's own scroll (to
        // the top, as no element has the `#` as its id) and once the card is
        // showing. `scroll-margin-top` on the card keeps it clear of the
        // sticky banner.
        set_timeout(
            move || {
                if let Some(card) = document().get_element_by_id(&card_id(post.slug)) {
                    card.scroll_into_view_with_bool(true);
                }
            },
            Duration::ZERO,
        );
    });

    let on_toggle = Callback::new(move |(slug, opening): (&'static str, bool)| {
        let current = location.hash.get_untracked();
        let target = if opening {
            slug
        } else if current.trim_start_matches('#') == slug {
            ""
        } else {
            // Closing a post the address doesn't name: leave it alone.
            return;
        };
        own_change.set_value(Some(target.to_owned()));
        let hash = if target.is_empty() {
            String::new()
        } else {
            format!("#{target}")
        };
        navigate(
            &format!("{}{hash}", location.pathname.get_untracked()),
            NavigateOptions {
                // No history entry per toggle, and no jump.
                replace: true,
                scroll: false,
                ..NavigateOptions::default()
            },
        );
    });

    view! {
        <section class="column">
            {if POSTS.is_empty() {
                view! {
                    <h1 class="page-title">"Posts"</h1>
                    <article class="card">
                        <p>"No posts yet. Check back soon."</p>
                    </article>
                }
                    .into_any()
            } else {
                view! {
                    // Heading with the Filter button, then the chips and the
                    // panel, kept close together rather than spaced like posts.
                    <div class="posts-controls">
                        <div class="posts-header">
                            <h1 class="page-title">"Posts"</h1>
                            <FilterButton state=filters />
                        </div>
                        <ActiveFilters state=filters />
                        <FilterPanel state=filters />
                    </div>
                    {POSTS
                        .iter()
                        .map(|post| {
                            let shown = Signal::derive(move || {
                                filter.with(|filter| filter.matches(post))
                            });
                            view! {
                                <PostCard
                                    post=post
                                    open=initial == Some(post.slug)
                                    open_request=open_request
                                    on_toggle=on_toggle
                                    shown=shown
                                />
                            }
                        })
                        .collect_view()}
                    <article class="card posts-none" hidden=move || !none_shown()>
                        <p>"No posts match these filters."</p>
                    </article>
                }
                    .into_any()
            }}
        </section>
    }
}

/// The post a `#slug` names, if there's one by that name.
fn slug_in(hash: &str) -> Option<&'static str> {
    posts::find(hash.trim_start_matches('#')).map(|post| post.slug)
}
