//! Site content and settings: everything you'd edit to change what the
//! site says, kept apart from the components that display it.

/// A labelled link: internal (`/path`) or external (`https://...`).
pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

/// Full site name, shown in the banner.
pub const SITE_NAME: &str = "Breadboards, Bare metal, and Backpropagation";

/// Whether the Analytics page is public: change this and redeploy.
///
/// - `true`: listed in the banner and shown at `/analytics` as normal.
/// - `false`: no banner link, and `/analytics` shows "Page not found", but
///   the page's content is still rendered into it, hidden, in
///   `<section id="analytics" hidden>`. A scraper that runs JavaScript (a
///   headless browser) can read it there; visitors don't see it.
pub const SHOW_ANALYTICS: bool = false;

/// Where the Analytics page lives.
pub const ANALYTICS_PATH: &str = "/analytics";

/// Banner navigation, in display order. To add a page, add a `Link` here
/// and a matching `<Route>` in `app.rs`. The banner shows [`nav_links`].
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
        href: ANALYTICS_PATH,
    },
];

/// The banner's links: [`NAV_LINKS`], without Analytics while it's hidden
/// ([`SHOW_ANALYTICS`]).
pub fn nav_links() -> impl Iterator<Item = &'static Link> {
    NAV_LINKS
        .iter()
        .filter(|link| SHOW_ANALYTICS || link.href != ANALYTICS_PATH)
}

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
    fn analytics_is_in_the_nav_only_when_shown() {
        assert!(NAV_LINKS.iter().any(|link| link.href == ANALYTICS_PATH));
        let listed = nav_links().any(|link| link.href == ANALYTICS_PATH);
        assert_eq!(listed, SHOW_ANALYTICS);
        // Hiding it takes away only that link.
        let others = NAV_LINKS.iter().filter(|link| link.href != ANALYTICS_PATH);
        assert!(
            others
                .into_iter()
                .all(|link| nav_links().any(|shown| shown.href == link.href))
        );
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
