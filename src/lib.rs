//! Breadboards, Bare metal, and Backpropagation: website frontend.
//!
//! - `site`: content and settings (names, links, bio)
//! - `app`: the root component, page shell and routes
//! - `components`: pieces shared across pages
//! - `pages`: one module per route
//! - `posts`: blog posts, generated from `content/posts/` by `build.rs`
//! - `post_filter`: filtering posts by date and tags
//! - `calendar`: month arithmetic for the date picker

pub mod app;
pub mod calendar;
pub mod components;
pub mod pages;
pub mod post_filter;
pub mod posts;
pub mod site;

pub use app::App;
