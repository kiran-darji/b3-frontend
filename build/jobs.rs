//! Jobs for the Experience page: `content/jobs/<slug>.md`. See the README
//! for the header fields.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::content;

const DIR: &str = "content/jobs";

/// The TOML header at the top of each job.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    title: String,
    company: String,
    #[serde(default)]
    location: Option<String>,
    /// `"YYYY-MM"`.
    start: String,
    /// `"YYYY-MM"`; left out for a current job.
    #[serde(default)]
    end: Option<String>,
    #[serde(default)]
    draft: bool,
}

/// A month as `(year, month)`, so tuples compare in time order.
type YearMonth = (i32, u32);

struct Job {
    slug: String,
    title: String,
    company: String,
    location: Option<String>,
    start: YearMonth,
    end: Option<YearMonth>,
    draft: bool,
    html: String,
}

/// Write `jobs.rs`: current jobs first, then by end month, most recent
/// first (as on a CV); ties by start month, then by slug.
pub fn build(include_drafts: bool, out_dir: &Path) {
    let mut jobs: Vec<Job> = content::load(DIR, parse)
        .into_iter()
        .filter(|job| include_drafts || !job.draft)
        .collect();
    // A current job ends after any month.
    let end = |job: &Job| job.end.unwrap_or((i32::MAX, 12));
    jobs.sort_by(|a, b| {
        end(b)
            .cmp(&end(a))
            .then_with(|| b.start.cmp(&a.start))
            .then_with(|| a.slug.cmp(&b.slug))
    });
    fs::write(out_dir.join("jobs.rs"), generate(&jobs)).expect("write jobs.rs");
}

fn parse(path: &Path) -> Result<Job, String> {
    let (meta, body): (FrontMatter, String) = content::read(path)?;
    let slug = content::file_stem(path)?;
    content::check_name("file name", slug)?;

    let start = year_month("start", &meta.start)?;
    let end = meta
        .end
        .as_deref()
        .map(|end| year_month("end", end))
        .transpose()?;
    if end.is_some_and(|end| end < start) {
        return Err("`end` is before `start`".into());
    }

    Ok(Job {
        slug: slug.to_owned(),
        title: meta.title,
        company: meta.company,
        location: meta.location,
        start,
        end,
        draft: meta.draft,
        html: content::markdown_to_html(&body),
    })
}

/// `"2024-03"` → `(2024, 3)`.
fn year_month(field: &str, text: &str) -> Result<YearMonth, String> {
    let bad = || format!("`{field}` must be a month like \"2024-03\", not \"{text}\"");
    let (year, month) = text.split_once('-').ok_or_else(bad)?;
    let (Ok(year), Ok(month)) = (year.parse::<i32>(), month.parse::<u32>()) else {
        return Err(bad());
    };
    if year.to_string().len() != 4 || !(1..=12).contains(&month) {
        return Err(bad());
    }
    Ok((year, month))
}

/// Rust source for a `Month`.
fn month((year, month): YearMonth) -> String {
    format!("Month {{ year: {year}, month: {month} }}")
}

/// Rust source for the `JOBS` array. `{:?}` on a `str` (or an `Option` of
/// one) gives valid, escaped Rust.
fn generate(jobs: &[Job]) -> String {
    let mut out = String::from("pub static JOBS: &[Job] = &[\n");
    for job in jobs {
        let end = job
            .end
            .map_or_else(|| "None".to_owned(), |end| format!("Some({})", month(end)));
        writeln!(
            out,
            "    Job {{ slug: {:?}, title: {:?}, company: {:?}, location: {:?}, start: {}, end: {end}, draft: {}, html: {:?} }},",
            job.slug,
            job.title,
            job.company,
            job.location.as_deref(),
            month(job.start),
            job.draft,
            job.html,
        )
        .expect("write to String");
    }
    out.push_str("];\n");
    out
}
