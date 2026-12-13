//! Shown for any path without a route.

use leptos::prelude::*;

/// Fallback page for unknown paths.
#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <section class="column">
            <article class="card">
                <h1>"Page not found"</h1>
                <p>"There's nothing at this address. " <a href="/">"Go to the home page"</a> "."</p>
            </article>
        </section>
    }
}
