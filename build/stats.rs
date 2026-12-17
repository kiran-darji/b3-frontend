//! Numbers for the Analytics page: the snapshot `scripts/fetch_stats.py`
//! writes daily, as `$OUT_DIR/stats.rs`, included by `src/stats.rs`.
//!
//! The deploy workflow puts the latest snapshot at `content/stats.json`
//! (from the `stats` branch; `just stats` does the same locally). Without
//! one, debug builds use `content/stats.sample.json` (made-up numbers, so
//! the page can be worked on) and release builds have no stats, which the
//! page says. A malformed snapshot fails the build with its path.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

const REAL: &str = "content/stats.json";
const SAMPLE: &str = "content/stats.sample.json";

/// A label and its count, e.g. `["/career", 10]`.
type Count = (String, u64);
/// A count and its uniques per day, by `YYYY-MM-DD`.
type Days = BTreeMap<String, (u64, u64)>;

#[derive(Deserialize)]
struct Snapshot {
    /// When it was fetched: `2026-12-17T05:17:00Z`.
    updated: String,
    site: Site,
    github: GitHub,
}

#[derive(Deserialize)]
struct Site {
    /// Page views and visits per day.
    daily: Days,
    pages: Vec<Count>,
    countries: Vec<Count>,
    devices: Vec<Count>,
    browsers: Vec<Count>,
    systems: Vec<Count>,
    referrers: Vec<Count>,
}

#[derive(Deserialize)]
struct GitHub {
    contributions: Vec<Count>,
    repos: Vec<Repo>,
    languages: Vec<Count>,
    /// Views and clones per day, by repo name.
    traffic: BTreeMap<String, Traffic>,
    referrers: Vec<Count>,
    paths: Vec<Count>,
}

#[derive(Deserialize)]
struct Repo {
    name: String,
    description: Option<String>,
    url: String,
    language: Option<String>,
    stars: u64,
    forks: u64,
    watchers: u64,
    archived: bool,
}

#[derive(Deserialize)]
struct Traffic {
    views: Days,
    clones: Days,
}

/// Write `stats.rs`. `allow_sample`: use the sample when there's no real
/// snapshot (debug builds only, so sample numbers never go live).
pub fn build(allow_sample: bool, out_dir: &Path) {
    // The whole folder, not the files: watching a file that doesn't exist
    // would rerun the build script on every build.
    println!("cargo::rerun-if-changed=content");
    let source = if Path::new(REAL).exists() {
        Some((REAL, false))
    } else if allow_sample {
        Some((SAMPLE, true))
    } else {
        None
    };
    let code = match source {
        None => "pub static STATS: Option<Stats> = None;\n".to_owned(),
        Some((path, sample)) => {
            let text = fs::read_to_string(path).unwrap_or_else(|err| panic!("{path}: {err}"));
            let snapshot: Snapshot =
                serde_json::from_str(&text).unwrap_or_else(|err| panic!("{path}: {err}"));
            generate(&snapshot, sample).unwrap_or_else(|err| panic!("{path}: {err}"))
        }
    };
    fs::write(out_dir.join("stats.rs"), code).expect("write stats.rs");
}

/// Rust source for a `Date` from `YYYY-MM-DD` (or the start of a timestamp).
fn date(text: &str) -> Result<String, String> {
    let bad = || format!("`{text}` is not a date like 2026-12-17");
    let day = text.get(..10).ok_or_else(bad)?;
    let mut parts = day.split('-').map(str::parse::<u32>);
    let (Some(Ok(year)), Some(Ok(month)), Some(Ok(day)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(bad());
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(bad());
    }
    Ok(format!("Date::new({year}, {month}, {day})"))
}

/// Rust source for a `&[Count]`.
fn counts(rows: &[Count]) -> String {
    let rows: Vec<String> = rows
        .iter()
        .map(|(label, count)| format!("Count {{ label: {label:?}, count: {count} }}"))
        .collect();
    format!("&[{}]", rows.join(", "))
}

/// Rust source for `STATS`. `{:?}` on a `str` gives valid, escaped Rust.
fn generate(snap: &Snapshot, sample: bool) -> Result<String, String> {
    let site = &snap.site;
    let mut days = String::new();
    for (day, (views, visits)) in &site.daily {
        write!(
            days,
            "SiteDay {{ date: {}, views: {views}, visits: {visits} }}, ",
            date(day)?
        )
        .expect("write to String");
    }

    let gh = &snap.github;
    let mut contributions = String::new();
    for (day, count) in &gh.contributions {
        write!(
            contributions,
            "Contribution {{ date: {}, count: {count} }}, ",
            date(day)?
        )
        .expect("write to String");
    }

    // All repos' traffic, summed per day.
    let mut traffic: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for repo in gh.traffic.values() {
        for (day, (count, _)) in &repo.views {
            traffic.entry(day).or_default().0 += count;
        }
        for (day, (count, _)) in &repo.clones {
            traffic.entry(day).or_default().1 += count;
        }
    }
    let mut traffic_days = String::new();
    for (day, (views, clones)) in traffic {
        write!(
            traffic_days,
            "TrafficDay {{ date: {}, views: {views}, clones: {clones} }}, ",
            date(day)?
        )
        .expect("write to String");
    }

    let mut repos = String::new();
    for repo in &gh.repos {
        let total = |pick: fn(&Traffic) -> &Days| -> u64 {
            gh.traffic.get(&repo.name).map_or(0, |traffic| {
                pick(traffic).values().map(|(count, _)| count).sum()
            })
        };
        write!(
            repos,
            "Repo {{ name: {:?}, description: {:?}, url: {:?}, language: {:?}, stars: {}, forks: {}, watchers: {}, archived: {}, views: {}, clones: {} }}, ",
            repo.name,
            repo.description.as_deref(),
            repo.url,
            repo.language.as_deref(),
            repo.stars,
            repo.forks,
            repo.watchers,
            repo.archived,
            total(|traffic| &traffic.views),
            total(|traffic| &traffic.clones),
        )
        .expect("write to String");
    }

    Ok(format!(
        "pub static STATS: Option<Stats> = Some(Stats {{
    sample: {sample},
    updated: {updated},
    site: Site {{
        days: &[{days}],
        pages: {pages},
        countries: {countries},
        devices: {devices},
        browsers: {browsers},
        systems: {systems},
        referrers: {site_referrers},
    }},
    github: GitHub {{
        contributions: &[{contributions}],
        repos: &[{repos}],
        languages: {languages},
        traffic: &[{traffic_days}],
        referrers: {gh_referrers},
        paths: {paths},
    }},
}});
",
        updated = date(&snap.updated)?,
        pages = counts(&site.pages),
        countries = counts(&site.countries),
        devices = counts(&site.devices),
        browsers = counts(&site.browsers),
        systems = counts(&site.systems),
        site_referrers = counts(&site.referrers),
        languages = counts(&gh.languages),
        gh_referrers = counts(&gh.referrers),
        paths = counts(&gh.paths),
    ))
}
