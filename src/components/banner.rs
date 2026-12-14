//! Site banner: the logo, the site name and the page navigation.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos_router::components::A;

use crate::site::{NAV_LINKS, SITE_NAME};

/// Top-of-page banner with the logo, the site name and a link for each page in
/// [`NAV_LINKS`]. The link for the current page gets `aria-current="page"`.
///
/// It also publishes its height as the CSS variable `--banner-height` on
/// `<html>`, so the sticky profile can sit just below it. The height changes
/// when the window is narrow enough for the nav to wrap under the site name.
#[component]
pub fn Banner() -> impl IntoView {
    let banner = NodeRef::<html::Header>::new();

    let publish_height = move || {
        let (Some(banner), Some(root)) = (banner.get_untracked(), document().document_element())
        else {
            return;
        };
        // Only fails if <html> has no style object, which can't happen.
        let _ = root
            .unchecked_into::<web_sys::HtmlElement>()
            .style()
            .set_property("--banner-height", &format!("{}px", banner.offset_height()));
    };

    Effect::new(move |_| {
        if banner.get().is_some() {
            publish_height();
        }
    });
    let resize = window_event_listener(ev::resize, move |_| publish_height());
    on_cleanup(move || resize.remove());

    view! {
        <header class="banner" node_ref=banner>
            <A href="/" attr:class="banner-title">
                // Decorative: the link's name is the site name beside it.
                <img class="banner-logo" src="/public/favicon.svg" alt="" />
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
