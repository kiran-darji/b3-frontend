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
                    "Hi, I'm Kiran. By day I work on AI/ML, data science and optimisation in the energy sector."
                </p>
                <p>
                    "Outside of work, I build projects at home that span electronics, embedded systems and machine learning: wiring up circuits on breadboards, writing code that runs on bare metal, and training models."
                </p>
                <p>
                    "This site is where I write about them. Blog posts will typically cover those topics, and they're here simply to share what I'm learning along the way."
                </p>
            </article>
        </section>
    }
}
