//! Experience page: job history as a timeline, with a skills panel.

use leptos::prelude::*;

use crate::components::skills::{SkillsButton, SkillsPanel};
use crate::components::timeline::Timeline;
use crate::jobs::JOBS;

/// `/experience`: every job, most recent first, each expanding in place.
/// The Skills button beside the heading opens a panel listing skills.
#[component]
pub fn Experience() -> impl IntoView {
    let skills_open = RwSignal::new(false);
    view! {
        <section class="column">
            <div class="page-controls">
                <div class="page-header">
                    <h1 class="page-title">"Experience"</h1>
                    <SkillsButton open=skills_open />
                </div>
                <SkillsPanel open=skills_open />
            </div>
            {if JOBS.is_empty() {
                view! {
                    <article class="card">
                        <p>"Nothing here yet. Check back soon."</p>
                    </article>
                }
                    .into_any()
            } else {
                view! { <Timeline jobs=JOBS /> }.into_any()
            }}
        </section>
    }
}
