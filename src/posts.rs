//! Blog posts, generated at build time by `build/posts.rs` from the
//! Markdown files in `content/posts/`. See the README for how to write a
//! post.

use crate::dates::Date;

/// One post. `html` is the body, already rendered from Markdown.
pub struct Post {
    /// URL part: the post is at `/posts/<slug>`.
    pub slug: &'static str,
    pub title: &'static str,
    pub date: Date,
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    /// Drafts only exist in debug builds (`just serve`).
    pub draft: bool,
    /// The body, or for a tabbed post, the part above the tabs (may be
    /// empty).
    pub html: &'static str,
    /// A tabbed post's sections (`tabs = true` in its header), one per `##`
    /// heading. Empty for an ordinary post.
    pub tabs: &'static [Tab],
}

/// One tab of a tabbed post.
pub struct Tab {
    /// The section's `##` heading, as plain text.
    pub title: &'static str,
    /// The section's body, without the heading.
    pub html: &'static str,
}

// Defines `pub static POSTS: &[Post]`, newest first.
include!(concat!(env!("OUT_DIR"), "/posts.rs"));

/// The post with this slug, if there is one.
#[must_use]
pub fn find(slug: &str) -> Option<&'static Post> {
    POSTS.iter().find(|post| post.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_unique() {
        for (i, post) in POSTS.iter().enumerate() {
            assert!(
                POSTS[i + 1..].iter().all(|other| other.slug != post.slug),
                "duplicate slug {}",
                post.slug
            );
        }
    }

    #[test]
    fn newest_first() {
        assert!(POSTS.windows(2).all(|pair| pair[0].date >= pair[1].date));
    }

    #[test]
    fn tabs_have_titles_and_bodies() {
        for tab in POSTS.iter().flat_map(|post| post.tabs) {
            assert!(!tab.title.is_empty());
            assert!(!tab.html.trim().is_empty(), "tab `{}` is empty", tab.title);
        }
    }

    #[test]
    fn find_returns_matching_post() {
        for post in POSTS {
            assert_eq!(find(post.slug).map(|found| found.title), Some(post.title));
        }
        assert!(find("no-such-post").is_none());
    }
}
