//! Analytics page: visits to this site (Cloudflare Web Analytics) and my
//! GitHub activity and repo traffic, from the daily snapshot in `stats`.
//! While it's hidden (`site::SHOW_ANALYTICS`), visitors see "Page not found"
//! and the content is rendered hidden underneath, for scraping.

use leptos::prelude::*;

use crate::components::charts::{BarList, BarRow, ColumnChart, ContributionCalendar, StatTiles};
use crate::dates::short_range;
use crate::pages::not_found::NotFound;
use crate::site::SHOW_ANALYTICS;
use crate::stats::{
    Count, GitHub, STATS, Stats, WINDOW_DAYS, capitalise, flag, group_digits, percent,
};

/// `/analytics`: three cards: this site, GitHub activity, and repos. The
/// content is always in `<section id="analytics">`, so a scraper finds it
/// in the same place whether or not it's shown.
#[component]
pub fn Analytics() -> impl IntoView {
    view! {
        {(!SHOW_ANALYTICS).then(|| view! { <NotFound /> })}
        <section class="column analytics" id="analytics" hidden=!SHOW_ANALYTICS>
            <div class="page-header">
                <h1 class="page-title">"Analytics"</h1>
            </div>
            {match &STATS {
                None => {
                    view! {
                        <article class="card">
                            <p>
                                "No numbers yet: they're fetched once a day. Check back tomorrow."
                            </p>
                        </article>
                    }
                        .into_any()
                }
                Some(stats) => {
                    view! {
                        <p class="analytics-updated">
                            {stats
                                .sample
                                .then(|| {
                                    view! { <span class="tag draft-badge">"Sample data"</span> }
                                })} {format!("Updated {}. Refreshed daily.", stats.updated)}
                        </p>
                        <SiteCard stats=stats />
                        <ActivityCard github=&stats.github />
                        <ReposCard stats=stats />
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

/// Rows for a [`BarList`], each printed as its count.
fn counted(rows: &[Count], label: impl Fn(&str) -> String) -> Vec<BarRow> {
    rows.iter()
        .map(|row| BarRow {
            label: label(row.label),
            count: row.count,
            value: group_digits(row.count),
        })
        .collect()
}

/// Rows for a [`BarList`], each printed as its share of the total.
fn shares(rows: &[Count], label: impl Fn(&str) -> String) -> Vec<BarRow> {
    let total = rows.iter().map(|row| row.count).sum();
    rows.iter()
        .map(|row| BarRow {
            label: label(row.label),
            count: row.count,
            value: percent(row.count, total),
        })
        .collect()
}

fn as_is(label: &str) -> String {
    label.to_owned()
}

/// "🇬🇧 GB" (just the code if it isn't one).
fn country(code: &str) -> String {
    flag(code).map_or_else(|| code.to_owned(), |flag| format!("{flag} {code}"))
}

#[component]
fn SiteCard(stats: &'static Stats) -> impl IntoView {
    let site = &stats.site;
    let (views, visits) = stats.site_totals();
    view! {
        <article class="card">
            <h2>"This site"</h2>
            <p class="analytics-note">
                {format!(
                    "The last {WINDOW_DAYS} days ({}), from Cloudflare Web Analytics: no cookies, and nothing that identifies a visitor.",
                    short_range(stats.window_start(), stats.updated),
                )}
            </p>
            <StatTiles tiles=vec![
                ("Page views", group_digits(views)),
                ("Visits", group_digits(visits)),
            ] />
            <h3>"Page views per day"</h3>
            <ColumnChart series=stats.site_series() unit="page views" />
            <div class="bar-lists">
                <BarList title="Top pages" rows=counted(site.pages, as_is) />
                <BarList title="Referrers (visits)" rows=counted(site.referrers, as_is) />
                <BarList title="Countries" rows=counted(site.countries, country) />
                <BarList title="Devices" rows=shares(site.devices, capitalise) />
                <BarList title="Browsers" rows=shares(site.browsers, as_is) />
                <BarList title="Operating systems" rows=shares(site.systems, as_is) />
            </div>
        </article>
    }
}

#[component]
fn ActivityCard(github: &'static GitHub) -> impl IntoView {
    let contributions: u64 = github.contributions.iter().map(|day| day.count).sum();
    let stars: u64 = github.repos.iter().map(|repo| repo.stars).sum();
    let forks: u64 = github.repos.iter().map(|repo| repo.forks).sum();
    view! {
        <article class="card">
            <h2>"GitHub activity"</h2>
            <StatTiles tiles=vec![
                ("Contributions (last year)", group_digits(contributions)),
                ("Public repos", group_digits(github.repos.len() as u64)),
                ("Stars", group_digits(stars)),
                ("Forks", group_digits(forks)),
            ] />
            <h3>"Contributions"</h3>
            <ContributionCalendar days=github.contributions />
            <div class="bar-lists">
                <BarList title="Languages" rows=shares(github.languages, as_is) />
            </div>
        </article>
    }
}

#[component]
fn ReposCard(stats: &'static Stats) -> impl IntoView {
    let github = &stats.github;
    let views: u64 = github.traffic.iter().map(|day| day.views).sum();
    let clones: u64 = github.traffic.iter().map(|day| day.clones).sum();
    let since = github.traffic.first().map_or_else(
        || "Traffic is counted from the first daily fetch.".to_owned(),
        |day| format!("Views and clones since {}, when tracking began.", day.date),
    );
    view! {
        <article class="card">
            <h2>"Repositories"</h2>
            <p class="analytics-note">{since} " GitHub doesn't say who: only how many."</p>
            <StatTiles tiles=vec![
                ("Repo views", group_digits(views)),
                ("Repo clones", group_digits(clones)),
            ] />
            <h3>"Repo views per day"</h3>
            <ColumnChart series=stats.traffic_series() unit="views" />
            <div class="repo-table-scroll">
                <table class="repo-table">
                    <thead>
                        <tr>
                            <th scope="col">"Repo"</th>
                            <th scope="col">"Stars"</th>
                            <th scope="col">"Forks"</th>
                            <th scope="col">"Watchers"</th>
                            <th scope="col">"Views"</th>
                            <th scope="col">"Clones"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {github
                            .repos
                            .iter()
                            .map(|repo| {
                                view! {
                                    <tr>
                                        <th scope="row">
                                            <a href=repo.url>{repo.name}</a>
                                            {repo
                                                .archived
                                                .then(|| view! { <span class="tag">"archived"</span> })}
                                            <span class="repo-meta">
                                                {[repo.language, repo.description]
                                                    .into_iter()
                                                    .flatten()
                                                    .collect::<Vec<_>>()
                                                    .join(" · ")}
                                            </span>
                                        </th>
                                        <td>{group_digits(repo.stars)}</td>
                                        <td>{group_digits(repo.forks)}</td>
                                        <td>{group_digits(repo.watchers)}</td>
                                        <td>{group_digits(repo.views)}</td>
                                        <td>{group_digits(repo.clones)}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
            <div class="bar-lists">
                <BarList title="Referrers (last 14 days)" rows=counted(github.referrers, as_is) />
                <BarList title="Popular pages (last 14 days)" rows=counted(github.paths, as_is) />
            </div>
        </article>
    }
}
