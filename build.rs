//! Build script: turns the Markdown posts in `content/posts/` into Rust data.
//!
//! Each post is `content/posts/YYYY-MM-DD-slug.md`: a TOML header between
//! `+++` lines, then the body in Markdown. The body is rendered to HTML here,
//! at build time, so the Markdown parser never ships to the browser. The
//! result is written to `$OUT_DIR/posts.rs` and included by `src/posts.rs`.
//!
//! Drafts (`draft = true`) are kept in debug builds (`just serve`) and left
//! out of release builds. Any malformed post fails the build with its path.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::Deserialize;

const POSTS_DIR: &str = "content/posts";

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
}

struct Post {
    slug: String,
    title: String,
    /// Already checked by the TOML parser to be a real date.
    date: toml::value::Date,
    summary: String,
    tags: Vec<String>,
    draft: bool,
    html: String,
}

fn main() {
    println!("cargo::rerun-if-changed={POSTS_DIR}");
    let include_drafts = env::var("PROFILE").as_deref() != Ok("release");

    let mut posts = Vec::new();
    if Path::new(POSTS_DIR).exists() {
        let mut paths: Vec<_> = fs::read_dir(POSTS_DIR)
            .expect("read content/posts")
            .map(|entry| entry.expect("read content/posts entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .collect();
        paths.sort();
        for path in paths {
            let post = parse_post(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
            if include_drafts || !post.draft {
                posts.push(post);
            }
        }
    }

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

    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("posts.rs");
    fs::write(out, generate(&posts)).expect("write posts.rs");
}

fn parse_post(path: &Path) -> Result<Post, String> {
    let source = fs::read_to_string(path).map_err(|err| err.to_string())?;
    let source = source.replace("\r\n", "\n");

    let rest = source
        .strip_prefix("+++\n")
        .ok_or("must start with a `+++` line, then the TOML header")?;
    let (header, body) = rest
        .split_once("\n+++\n")
        .ok_or("the TOML header must end with a `+++` line")?;
    let meta: FrontMatter = toml::from_str(header).map_err(|err| format!("bad header: {err}"))?;

    let date = match (meta.date.date, meta.date.time, meta.date.offset) {
        (Some(date), None, None) => date,
        _ => return Err("`date` must be a plain date like 2026-12-20".into()),
    };

    // File name: YYYY-MM-DD-slug.md, with the date matching the header.
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or("file name is not valid UTF-8")?;
    let slug = stem
        .strip_prefix(&format!("{date}-"))
        .ok_or_else(|| format!("file name must start with the post's date: `{date}-<slug>.md`"))?;
    if !is_simple_name(slug) {
        return Err(format!(
            "slug `{slug}` must be lowercase letters, digits and hyphens"
        ));
    }
    // Tags follow the same rule, so `Rust` and `rust` can't become two
    // different tags in the posts filter.
    if let Some(tag) = meta.tags.iter().find(|tag| !is_simple_name(tag)) {
        return Err(format!(
            "tag `{tag}` must be lowercase letters, digits and hyphens"
        ));
    }

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;
    let mut html = String::new();
    html::push_html(
        &mut html,
        Parser::new_ext(body, options).map(demote_heading),
    );

    Ok(Post {
        slug: slug.to_owned(),
        title: meta.title,
        date,
        summary: meta.summary,
        tags: meta.tags,
        draft: meta.draft,
        html,
    })
}

/// Lowercase letters, digits and hyphens, and not empty: the rule for
/// slugs and tags.
fn is_simple_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Shift a heading one level down (`##` becomes `<h3>`). On the Posts page
/// each post's title is an `<h2>`, so its sections must start at `<h3>` to
/// sit under it in the page outline. `######` stays at `<h6>`.
fn demote_heading(event: Event<'_>) -> Event<'_> {
    fn lower(level: HeadingLevel) -> HeadingLevel {
        match level {
            HeadingLevel::H1 => HeadingLevel::H2,
            HeadingLevel::H2 => HeadingLevel::H3,
            HeadingLevel::H3 => HeadingLevel::H4,
            HeadingLevel::H4 => HeadingLevel::H5,
            HeadingLevel::H5 | HeadingLevel::H6 => HeadingLevel::H6,
        }
    }
    match event {
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Event::Start(Tag::Heading {
            level: lower(level),
            id,
            classes,
            attrs,
        }),
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
        other => other,
    }
}

/// Rust source for the `POSTS` array. `{:?}` on a `str` gives a valid,
/// escaped Rust string literal.
fn generate(posts: &[Post]) -> String {
    let mut out = String::from("pub static POSTS: &[Post] = &[\n");
    for post in posts {
        let tags: Vec<String> = post.tags.iter().map(|tag| format!("{tag:?}")).collect();
        writeln!(
            out,
            "    Post {{ slug: {:?}, title: {:?}, date: Date::new({}, {}, {}), summary: {:?}, tags: &[{}], draft: {}, html: {:?} }},",
            post.slug,
            post.title,
            post.date.year,
            post.date.month,
            post.date.day,
            post.summary,
            tags.join(", "),
            post.draft,
            post.html,
        )
        .expect("write to String");
    }
    out.push_str("];\n");
    out
}
