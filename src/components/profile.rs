//! Author profile: photo, name, short bio and links. Shown beside the
//! central column on wide screens and above it on narrow ones.

use leptos::prelude::*;

/// A link to an external profile or site.
pub struct ProfileLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub const PROFILE_NAME: &str = "Kiran Darji";

/// What I work on, shown under the name separated by bars.
pub const PROFILE_AREAS: &[&str] = &["AI/ML", "Data Science", "Optimisation", "Research"];

/// The field, shown on its own line under the areas.
pub const PROFILE_FIELD: &str = "Energy Sector";

/// The areas joined with bars. The non-breaking space before each bar
/// stops a wrapped line from starting with a bar.
fn areas_line() -> String {
    PROFILE_AREAS.join("\u{a0}| ")
}

/// Profile links, in display order.
pub const PROFILE_LINKS: &[ProfileLink] = &[
    ProfileLink {
        label: "GitHub",
        href: "https://github.com/kiran-darji",
    },
    ProfileLink {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/kiran-darji/",
    },
];

/// Sidebar card with the author's photo, name, bio and links.
#[component]
pub fn Profile() -> impl IntoView {
    view! {
        <aside class="profile" aria-label="About the author">
            <img
                class="profile-photo"
                src="/public/profile.jpg"
                alt=format!("Photo of {PROFILE_NAME}")
                width="827"
                height="827"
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
