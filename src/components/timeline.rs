//! The Experience page's timeline: a vertical line with a dot for each job.
//! Clicking a job expands it in place to show its description.

use leptos::prelude::*;

use crate::components::expanding_body::ExpandingBody;
use crate::jobs::Job;

/// The jobs in the order given (the most recent first), joined by a line.
#[component]
pub fn Timeline(jobs: &'static [Job]) -> impl IntoView {
    view! {
        <ol class="timeline">
            {jobs.iter().map(|job| view! { <TimelineEntry job=job /> }).collect_view()}
        </ol>
    }
}

/// One job: a dot on the line, then the title, company and dates. Clicking
/// anywhere on those toggles the description. The dot fills in while it's
/// open; a current job's dot has an accent ring.
#[component]
fn TimelineEntry(job: &'static Job) -> impl IntoView {
    let (is_open, set_open) = signal(false);
    let id = format!("job_{}", job.slug);
    let body_id = format!("{id}_body");

    view! {
        <li class="timeline-entry" id=id class:open=is_open class:current=job.end.is_none()>
            <span class="timeline-dot" aria-hidden="true"></span>
            <div class="timeline-header">
                <h2>
                    <button
                        type="button"
                        aria-expanded=move || is_open.get().to_string()
                        aria-controls=body_id.clone()
                        on:click=move |_| set_open.update(|open| *open = !*open)
                    >
                        {job.title}
                    </button>
                </h2>
                <p class="timeline-meta">
                    <span class="timeline-company">{job.company}</span>
                    <span>{job.dates()}</span>
                    {job.location.map(|location| view! { <span>{location}</span> })}
                    {job.draft.then(|| view! { <span class="draft-badge">"Draft"</span> })}
                </p>
            </div>
            <ExpandingBody id=body_id open=is_open.into() html=job.html />
        </li>
    }
}
