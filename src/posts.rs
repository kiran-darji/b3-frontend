//! Blog posts, generated at build time by `build.rs` from the Markdown files
//! in `content/posts/`. See the README for how to write a post.

/// One post. `html` is the body, already rendered from Markdown.
pub struct Post {
    /// URL part: the post is at `/posts/<slug>`.
    pub slug: &'static str,
    pub title: &'static str,
    /// ISO date, `YYYY-MM-DD`.
    pub date: &'static str,
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    /// Drafts only exist in debug builds (`just serve`).
    pub draft: bool,
    pub html: &'static str,
}

// Defines `pub static POSTS: &[Post]`, newest first.
include!(concat!(env!("OUT_DIR"), "/posts.rs"));

/// The post with this slug, if there is one.
#[must_use]
pub fn find(slug: &str) -> Option<&'static Post> {
    POSTS.iter().find(|post| post.slug == slug)
}

/// `2026-12-20` → `20 December 2026`. Anything unexpected is returned as is.
#[must_use]
pub fn format_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = iso.splitn(3, '-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return iso.to_owned();
    };
    let (Ok(month), Ok(day)) = (month.parse::<usize>(), day.parse::<u32>()) else {
        return iso.to_owned();
    };
    match MONTHS.get(month.wrapping_sub(1)) {
        Some(name) => format!("{day} {name} {year}"),
        None => iso.to_owned(),
    }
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
    fn dates_are_valid_and_newest_first() {
        for post in POSTS {
            assert_ne!(format_date(post.date), post.date, "bad date {}", post.date);
        }
        assert!(POSTS.windows(2).all(|pair| pair[0].date >= pair[1].date));
    }

    #[test]
    fn find_returns_matching_post() {
        for post in POSTS {
            assert_eq!(find(post.slug).map(|found| found.title), Some(post.title));
        }
        assert!(find("no-such-post").is_none());
    }

    #[test]
    fn formats_dates() {
        assert_eq!(format_date("2026-12-20"), "20 December 2026");
        assert_eq!(format_date("2027-01-05"), "5 January 2027");
        assert_eq!(format_date("2026-13-01"), "2026-13-01");
        assert_eq!(format_date("not a date"), "not a date");
    }
}
