//! The Experience page's "Skills" button and the panel it opens.

use leptos::prelude::*;

use crate::skills::SKILLS;

const PANEL_ID: &str = "skills_panel";

/// Opens and closes the skills panel; styled like the posts' Filter button.
#[component]
pub fn SkillsButton(open: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="pill-button"
            aria-expanded=move || open.get().to_string()
            aria-controls=PANEL_ID
            on:click=move |_| open.update(|open| *open = !*open)
        >
            // Four squares
            <svg class="pill-icon" viewBox="0 0 16 16" aria-hidden="true">
                <path d="M2 2h5v5H2zM9 2h5v5H9zM2 9h5v5H2zM9 9h5v5H9z" />
            </svg>
            "Skills"
        </button>
    }
}

/// Every skill group, each as a row of tags, shown while `open`.
#[component]
pub fn SkillsPanel(open: RwSignal<bool>) -> impl IntoView {
    view! {
        <div
            class="panel skills-panel"
            id=PANEL_ID
            role="region"
            aria-label="Skills"
            hidden=move || !open.get()
        >
            {SKILLS
                .iter()
                .map(|group| {
                    view! {
                        <div class="skills-group">
                            <h2>{group.name}</h2>
                            <ul>
                                {group
                                    .skills
                                    .iter()
                                    .map(|skill| view! { <li class="tag">{*skill}</li> })
                                    .collect_view()}
                            </ul>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
