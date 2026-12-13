//! Site banner: the site name and the page navigation.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::site::{NAV_LINKS, SITE_NAME};

/// Top-of-page banner with the site name and a link for each page in
/// [`NAV_LINKS`]. The link for the current page gets `aria-current="page"`.
#[component]
pub fn Banner() -> impl IntoView {
    view! {
        <header class="banner">
            <A href="/" attr:class="banner-title">
                {SITE_NAME}
            </A>
            <nav class="banner-nav" aria-label="Main">
                <ul>
                    {NAV_LINKS
                        .iter()
                        .map(|link| {
                            view! {
                                <li>
                                    <A href=link.href>{link.label}</A>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </nav>
        </header>
    }
}
