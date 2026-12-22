//! Blog posts: `content/posts/YYYY-MM-DD-slug.md`, with the date in the
//! file name matching the header. See the README for the header fields.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::content::{self, Section};

const DIR: &str = "content/posts";

/// The TOML header at the top of each post.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    title: String,
    date: toml::value::Datetime,
    summary: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    draft: bool,
    /// Show each `##` section as a tab.
    #[serde(default)]
    tabs: bool,
}

struct Post {
    slug: String,
    title: String,
    /// Already checked by the TOML parser to be a real date.
    date: toml::value::Date,
    summary: String,
    tags: Vec<String>,
    draft: bool,
    /// The whole body, or with `tabs`, the part before the first `##`.
    html: String,
    /// With `tabs`: one per `##` section. Empty otherwise.
    tabs: Vec<Section>,
}

/// Write `posts.rs`: the posts, newest first.
pub fn build(include_drafts: bool, out_dir: &Path) {
    let mut posts: Vec<Post> = content::load(DIR, parse)
        .into_iter()
        .filter(|post| include_drafts || !post.draft)
        .collect();

    let mut slugs = HashSet::new();
    for post in &posts {
        assert!(
            slugs.insert(&post.slug),
            "two posts have the slug `{}`",
            post.slug
        );
    }

    // Newest first; same-day posts by slug so the order is stable.
    let day = |post: &Post| (post.date.year, post.date.month, post.date.day);
    posts.sort_by(|a, b| day(b).cmp(&day(a)).then_with(|| a.slug.cmp(&b.slug)));

    fs::write(out_dir.join("posts.rs"), generate(&posts)).expect("write posts.rs");
}

fn parse(path: &Path) -> Result<Post, String> {
    let (meta, body): (FrontMatter, String) = content::read(path)?;

    let date = match (meta.date.date, meta.date.time, meta.date.offset) {
        (Some(date), None, None) => date,
        _ => return Err("`date` must be a plain date like 2026-12-20".into()),
    };

    let slug = content::file_stem(path)?
        .strip_prefix(&format!("{date}-"))
        .ok_or_else(|| format!("file name must start with the post's date: `{date}-<slug>.md`"))?;
    content::check_name("slug", slug)?;
    // Tags follow the same rule, so `Rust` and `rust` can't become two
    // different tags in the posts filter.
    for tag in &meta.tags {
        content::check_name("tag", tag)?;
    }

    let (html, tabs) = if meta.tabs {
        content::markdown_to_sections(&body)?
    } else {
        (content::markdown_to_html(&body), Vec::new())
    };

    Ok(Post {
        slug: slug.to_owned(),
        title: meta.title,
        date,
        summary: meta.summary,
        tags: meta.tags,
        draft: meta.draft,
        html,
        tabs,
    })
}

/// Rust source for the `POSTS` array. `{:?}` on a `str` gives a valid,
/// escaped Rust string literal.
fn generate(posts: &[Post]) -> String {
    let mut out = String::from("pub static POSTS: &[Post] = &[\n");
    for post in posts {
        let tags: Vec<String> = post.tags.iter().map(|tag| format!("{tag:?}")).collect();
        let tabs: Vec<String> = post
            .tabs
            .iter()
            .map(|tab| format!("Tab {{ title: {:?}, html: {:?} }}", tab.title, tab.html))
            .collect();
        writeln!(
            out,
            "    Post {{ slug: {:?}, title: {:?}, date: Date::new({}, {}, {}), summary: {:?}, tags: &[{}], draft: {}, html: {:?}, tabs: &[{}] }},",
            post.slug,
            post.title,
            post.date.year,
            post.date.month,
            post.date.day,
            post.summary,
            tags.join(", "),
            post.draft,
            post.html,
            tabs.join(", "),
        )
        .expect("write to String");
    }
    out.push_str("];\n");
    out
}
