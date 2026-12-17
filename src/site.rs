//! Site content and settings: everything you'd edit to change what the
//! site says, kept apart from the components that display it.

/// A labelled link: internal (`/path`) or external (`https://...`).
pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

/// Full site name, shown in the banner.
pub const SITE_NAME: &str = "Breadboards, Bare metal, and Backpropagation";

/// Banner navigation, in display order. To add a page, add a `Link` here
/// and a matching `<Route>` in `app.rs`.
pub const NAV_LINKS: &[Link] = &[
    Link {
        label: "Home",
        href: "/",
    },
    Link {
        label: "Posts",
        href: "/posts",
    },
    Link {
        label: "Career",
        href: "/career",
    },
    Link {
        label: "Analytics",
        href: "/analytics",
    },
];

pub const PROFILE_NAME: &str = "Kiran Darji";

/// Profile photo, served from `public/`, and its size in pixels.
pub const PROFILE_PHOTO: &str = "/public/profile.jpg";
pub const PROFILE_PHOTO_SIZE: u32 = 400;

/// What I work on, shown under the name separated by bars.
pub const PROFILE_AREAS: &[&str] = &["AI/ML", "Data Science", "Optimisation", "Research"];

/// The field, shown on its own line under the areas.
pub const PROFILE_FIELD: &str = "Energy Sector";

/// Profile links, in display order.
pub const PROFILE_LINKS: &[Link] = &[
    Link {
        label: "GitHub",
        href: "https://github.com/kiran-darji",
    },
    Link {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/kiran-darji/",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_first_nav_link() {
        assert_eq!(NAV_LINKS[0].label, "Home");
        assert_eq!(NAV_LINKS[0].href, "/");
    }

    #[test]
    fn nav_hrefs_are_unique_absolute_paths() {
        for (i, link) in NAV_LINKS.iter().enumerate() {
            assert!(link.href.starts_with('/'), "{} is not absolute", link.href);
            assert!(
                NAV_LINKS[i + 1..]
                    .iter()
                    .all(|other| other.href != link.href),
                "duplicate href {}",
                link.href
            );
        }
    }

    #[test]
    fn profile_links_are_external() {
        for link in PROFILE_LINKS {
            assert!(
                link.href.starts_with("https://"),
                "{} is not https",
                link.href
            );
        }
    }
}
