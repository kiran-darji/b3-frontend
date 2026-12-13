//! Home page.

use leptos::prelude::*;

/// Landing page. Each child of `.column` is a section, stacked vertically.
#[component]
pub fn Home() -> impl IntoView {
    view! {
        <section class="column">
            <article class="card">
                <h2>"Welcome"</h2>
                <p>
                    "Posts about electronics, embedded systems and machine learning are coming soon."
                </p>
            </article>
        </section>
    }
}
