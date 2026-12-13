//! Breadboards, Bare metal, and Backpropagation: website frontend.

pub mod components;
pub mod pages;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use components::banner::Banner;
use components::profile::Profile;
use pages::home::Home;

/// Full site name, shown in the banner.
pub const SITE_NAME: &str = "Breadboards, Bare metal, and Backpropagation";

/// A link in the banner's navigation.
pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

/// Banner navigation, in display order. To add a page, add a `NavLink`
/// here and a matching `<Route>` in [`App`].
pub const NAV_LINKS: &[NavLink] = &[NavLink {
    label: "Home",
    href: "/",
}];

/// Root component, mounted to `<body>` by `src/main.rs`.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <div class="site">
                <Banner />
                <div class="layout">
                    <Profile />
                    <main class="content">
                        <Routes fallback=|| view! { <p>"Page not found."</p> }>
                            <Route path=path!("/") view=Home />
                        </Routes>
                    </main>
                </div>
            </div>
        </Router>
    }
}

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
}
