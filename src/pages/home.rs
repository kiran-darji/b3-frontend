//! Home page.

use leptos::prelude::*;

/// Landing page. Each child of `.column` is a section, stacked vertically.
#[component]
pub fn Home() -> impl IntoView {
    view! {
        <section class="column">
            <article class="card">
                <h1>"Welcome"</h1>
                <p>
                    "Hello! My name is Kiran, and I am a Python developer and research engineer in the energy sector, where I work on AI/ML and optimisation problems."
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
