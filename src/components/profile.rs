//! Author profile: photo, name, short bio and links. Shown beside the
//! central column on wide screens and above it on narrow ones.

use leptos::prelude::*;

use crate::site::{
    PROFILE_AREAS, PROFILE_FIELD, PROFILE_LINKS, PROFILE_NAME, PROFILE_PHOTO, PROFILE_PHOTO_SIZE,
};

/// The areas joined with bars. The non-breaking space before each bar
/// stops a wrapped line from starting with a bar.
fn areas_line() -> String {
    PROFILE_AREAS.join("\u{a0}| ")
}

/// Sidebar card with the author's photo, name, bio and links.
#[component]
pub fn Profile() -> impl IntoView {
    view! {
        <aside class="profile" aria-label="About the author">
            <img
                class="profile-photo"
                src=PROFILE_PHOTO
                alt=format!("Photo of {PROFILE_NAME}")
                width=PROFILE_PHOTO_SIZE
                height=PROFILE_PHOTO_SIZE
            />
            <h2 class="profile-name">{PROFILE_NAME}</h2>
            <p class="profile-bio">{areas_line()} <br /> {PROFILE_FIELD}</p>
            <ul class="profile-links">
                {PROFILE_LINKS
                    .iter()
                    .map(|link| {
                        view! {
                            <li>
                                <a href=link.href target="_blank" rel="noopener noreferrer">
                                    {link.label}
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_are_bar_separated() {
        assert_eq!(
            areas_line(),
            "AI/ML\u{a0}| Data Science\u{a0}| Optimisation\u{a0}| Research"
        );
    }
}
