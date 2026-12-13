//! Build script: turns the Markdown files in `content/` into Rust data.
//!
//! - `content/posts/` → `$OUT_DIR/posts.rs`, included by `src/posts.rs`
//! - `content/jobs/` → `$OUT_DIR/jobs.rs`, included by `src/jobs.rs`
//!
//! Each file is a TOML header between `+++` lines, then a Markdown body,
//! rendered to HTML here so the Markdown parser never ships to the browser.
//! Drafts (`draft = true`) are kept in debug builds (`just serve`) and left
//! out of release builds. Any malformed file fails the build with its path.

mod content;
mod jobs;
mod posts;

use std::env;
use std::path::PathBuf;

fn main() {
    let include_drafts = env::var("PROFILE").as_deref() != Ok("release");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    posts::build(include_drafts, &out_dir);
    jobs::build(include_drafts, &out_dir);
}
