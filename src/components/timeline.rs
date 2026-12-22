//! The Career page's timeline: a vertical line with a dot for each job,
//! and git-style branches for jobs that ran alongside another. Clicking a
//! job expands it in place to show its description.

use leptos::prelude::*;

use crate::components::expanding_body::ExpandingBody;
use crate::jobs::Job;
use crate::timeline_graph::{self, Curve, From, Line, Part, Row, Span, To};

/// The jobs in the order given (the most recent first), joined by lines
/// laid out by [`timeline_graph::layout`].
#[component]
pub fn Timeline(jobs: &'static [Job]) -> impl IntoView {
    let spans: Vec<Span> = jobs
        .iter()
        .map(|job| Span {
            branch: job.alongside.is_some(),
            start: job.start,
            end: job.end,
        })
        .collect();
    let layout = timeline_graph::layout(&spans);
    view! {
        <ol class="timeline" style=format!("--lanes: {}", layout.lanes)>
            {jobs
                .iter()
                .zip(layout.rows)
                .map(|(job, row)| {
                    let alongside = job
                        .alongside
                        .and_then(|slug| jobs.iter().find(|main| main.slug == slug))
                        .map(|main| main.title);
                    // The title of the job this one ran alongside, if any.
                    view! { <TimelineEntry job=job row=row alongside=alongside /> }
                })
                .collect_view()}
        </ol>
    }
}

/// One job: its dot and the lines and curves through its row, then the
/// title, company and dates. Clicking anywhere on those toggles the
/// description; the arrow before the title points down while it's open,
/// and the dot fills in. A current job's dot has an accent ring.
/// `alongside` is the title of the job this one branches off, said to
/// screen readers, which don't see the drawing.
#[component]
fn TimelineEntry(job: &'static Job, row: Row, alongside: Option<&'static str>) -> impl IntoView {
    let (is_open, set_open) = signal(false);
    let id = format!("job_{}", job.slug);
    let body_id = format!("{id}_body");

    view! {
        <li
            class="timeline-entry"
            id=id
            class:open=is_open
            class:current=job.end.is_none()
            class:branch=job.alongside.is_some()
            class:uses-gap=row.uses_gap()
            style=format!("--lane: {}", row.lane)
        >
            <span class="timeline-graph" aria-hidden="true">
                {row.lines.iter().map(|&line| line_view(line)).collect_view()}
                {row.curves.iter().map(|&curve| curve_view(curve)).collect_view()}
            </span>
            <span class="timeline-dot" aria-hidden="true"></span>
            <div class="toggle-header timeline-header">
                <h2>
                    <button
                        type="button"
                        aria-expanded=move || is_open.get().to_string()
                        aria-controls=body_id.clone()
                        on:click=move |_| set_open.update(|open| *open = !*open)
                    >
                        <span class="toggle-icon" aria-hidden="true"></span>
                        {job.title}
                    </button>
                </h2>
                <p class="timeline-meta">
                    <span class="timeline-company">{job.company}</span>
                    <span>{job.dates()}</span>
                    {alongside
                        .map(|title| {
                            view! {
                                <span class="visually-hidden">{format!("alongside {title}")}</span>
                            }
                        })}
                    {job.location.map(|location| view! { <span>{location}</span> })}
                    {job
                        .labels
                        .iter()
                        .map(|label| view! { <span class="tag timeline-label">{*label}</span> })
                        .collect_view()}
                </p>
            </div>
            <ExpandingBody id=body_id open=is_open.into()>
                // Rendered from Markdown at build time (build/).
                <div class="prose" inner_html=job.html></div>
            </ExpandingBody>
        </li>
    }
}

/// A straight piece of a lane, placed by its classes (see timeline.css).
fn line_view(line: Line) -> impl IntoView {
    let from = match line.from {
        From::Top => "from-top",
        From::Dot => "from-dot",
    };
    let to = match line.to {
        To::Dot => "to-dot",
        To::Gap => "to-gap",
        To::Bottom => "to-bottom",
    };
    let branch = line.lane > 0;
    view! {
        <span
            class=format!("timeline-line {from} {to}")
            class:branch=branch
            style=format!("--lane: {}", line.lane)
        ></span>
    }
}

/// A curve between two lanes in the gap below a row. The SVG is stretched
/// to fit the gap; the stroke keeps its width.
fn curve_view(curve: Curve) -> impl IntoView {
    let (x1, x2) = if curve.from < curve.to {
        (0, 1)
    } else {
        (1, 0)
    };
    let part = match curve.part {
        Part::Whole => "whole",
        Part::Top => "top-half",
        Part::Bottom => "bottom-half",
    };
    view! {
        <svg
            class=format!("timeline-curve {part}")
            style=format!(
                "--from: {}; --to: {}",
                curve.from.min(curve.to),
                curve.from.max(curve.to),
            )
            viewBox="0 0 1 1"
            preserveAspectRatio="none"
        >
            <path d=format!("M {x1} 0 C {x1} 0.6 {x2} 0.4 {x2} 1") />
        </svg>
    }
}
