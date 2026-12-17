//! Root component: router, page shell and routes.

use leptos::prelude::*;
use leptos_router::components::{Redirect, Route, Router, Routes};
use leptos_router::path;

use crate::components::banner::Banner;
use crate::components::profile::Profile;
use crate::pages::analytics::Analytics;
use crate::pages::career::Career;
use crate::pages::home::Home;
use crate::pages::not_found::NotFound;
use crate::pages::posts::Posts;

/// Root component, mounted to `<body>` by `src/main.rs`. Every page shares
/// the banner and profile; the route picks what goes in the central column.
/// Keep the routes in step with `site::NAV_LINKS`.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <div class="site">
                <Banner />
                <div class="layout">
                    <Profile />
                    <main class="content">
                        <Routes fallback=NotFound>
                            <Route path=path!("/") view=Home />
                            <Route path=path!("/posts") view=Posts />
                            <Route path=path!("/career") view=Career />
                            // Hidden pages still render, for scraping: see `site::SHOW_ANALYTICS`
                            <Route path=path!("/analytics") view=Analytics />
                            // The Career page's old address, for links to it
                            <Route
                                path=path!("/experience")
                                view=|| view! { <Redirect path="/career" /> }
                            />
                        </Routes>
                    </main>
                </div>
            </div>
        </Router>
    }
}
