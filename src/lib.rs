//! Breadboards, Bare metal, and Backpropagation: website frontend.
//!
//! - `site`: content and settings (names, links, bio)
//! - `app`: the root component, page shell and routes
//! - `components`: pieces shared across pages
//! - `pages`: one module per route

pub mod app;
pub mod components;
pub mod pages;
pub mod site;

pub use app::App;
