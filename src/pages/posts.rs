//! Posts page: every post, newest first, each expanding in place.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_location, use_navigate};

use crate::components::filters::{ActiveFilters, FilterButton, FilterPanel, FilterState};
use crate::components::post_card::{PostCard, card_id};
use crate::posts::{self, POSTS};

/// `/posts`: all posts, collapsed, with filters by date and tag. See
/// [`use_linked_post`] for how the address follows the open post.
#[component]
pub fn Posts() -> impl IntoView {
    let filters = FilterState::default();
    let linked = use_linked_post(filters);
    let none_shown = move || filters.shown_count() == 0;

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
                            view! {
                                <PostCard
                                    post=post
                                    open=linked.initial == Some(post.slug)
                                    open_request=linked.open_request
                                    on_toggle=linked.on_toggle
                                    shown=Signal::derive(move || filters.shows(post))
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

/// What the post cards need to keep the address and the open post in step.
struct LinkedPost {
    /// The post named in the address when the page loads. It starts open,
    /// so it doesn't animate open.
    initial: Option<&'static str>,
    /// Asks a card to open: set when a link to it is followed.
    open_request: RwSignal<Option<&'static str>>,
    /// For the cards to report `(slug, opening)` when the reader toggles one.
    on_toggle: Callback<(&'static str, bool)>,
}

/// Keeps the address and the open post in step, both ways:
///
/// - Expanding a post sets the address to `/posts#<slug>`, so it can be
///   copied as a link; collapsing that post removes the `#`. This goes
///   through the router (so it knows the current `#`), replacing the history
///   entry and without scrolling.
/// - Going to `/posts#<slug>`, from anywhere including a link on this page,
///   expands that post, clears the filters if they hide it, and scrolls to
///   it.
fn use_linked_post(filters: FilterState) -> LinkedPost {
    let location = use_location();
    let navigate = use_navigate();
    let post_in = |hash: &str| posts::find(hash.trim_start_matches('#'));

    let initial = post_in(&location.hash.get_untracked()).map(|post| post.slug);
    let open_request = RwSignal::new(None);
    // The slug (or "") a card last put in the address itself, so following
    // that change doesn't scroll the page.
    let own_change = StoredValue::new(None::<&'static str>);

    Effect::new(move |_| {
        let hash = location.hash.get();
        let wanted = hash.trim_start_matches('#');
        if own_change.try_update_value(Option::take).flatten() == Some(wanted) {
            return;
        }
        let Some(post) = post_in(wanted) else {
            return;
        };
        if !filters.filter.with_untracked(|filter| filter.matches(post)) {
            filters.clear();
        }
        open_request.set(Some(post.slug));
        // Scroll in the next task: after the router's own scroll (to the
        // top, as no element has the bare slug as its id) and once the card
        // is showing. `scroll-margin-top` on the card keeps it clear of the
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
        let named = post_in(&location.hash.get_untracked()).is_some_and(|post| post.slug == slug);
        let target = match (opening, named) {
            (true, _) => slug,
            (false, true) => "",
            // Closing a post the address doesn't name: leave it alone.
            (false, false) => return,
        };
        own_change.set_value(Some(target));
        let hash = if target.is_empty() {
            String::new()
        } else {
            format!("#{target}")
        };
        navigate(
            &format!("{}{hash}", location.pathname.get_untracked()),
            NavigateOptions {
                replace: true,
                scroll: false,
                ..NavigateOptions::default()
            },
        );
    });

    LinkedPost {
        initial,
        open_request,
        on_toggle,
    }
}
