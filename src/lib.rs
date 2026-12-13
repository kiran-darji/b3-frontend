//! Breadboards, Bare metal, and Backpropagation: website frontend.
//!
//! - `site`: content and settings (names, links, bio)
//! - `app`: the root component, page shell and routes
//! - `components`: pieces shared across pages
//! - `pages`: one module per route
//! - `posts`: blog posts, generated from `content/posts/` by `build.rs`
//! - `filter`: filtering posts by date and tags
//! - `dates`: the `Date` type and calendar arithmetic

pub mod app;
pub mod components;
pub mod dates;
pub mod filter;
pub mod pages;
pub mod posts;
pub mod site;

pub use app::App;
