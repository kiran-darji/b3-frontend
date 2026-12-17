//! Charts for the Analytics page, in plain HTML and CSS (no chart library):
//! stat tiles, a column chart of a daily series, a bar list of top items
//! and a contribution calendar. Every mark has a tooltip (`title`) and each
//! chart has an accessible name; the column chart also has a table view.

use leptos::prelude::*;

use crate::dates::{Date, short_range};
use crate::stats::{Contribution, capitalise, group_digits, level, nice_ceiling};

/// Headline numbers in a row: each a label and its value.
#[component]
pub fn StatTiles(tiles: Vec<(&'static str, String)>) -> impl IntoView {
    view! {
        <dl class="stat-tiles">
            {tiles
                .into_iter()
                .map(|(label, value)| {
                    view! {
                        <div class="stat-tile">
                            <dt>{label}</dt>
                            <dd>{value}</dd>
                        </div>
                    }
                })
                .collect_view()}
        </dl>
    }
}

/// One column per day, on a scale from 0 to a round number, with the first
/// and last dates underneath and a "Show as table" view.
#[component]
pub fn ColumnChart(
    /// One value per day, oldest first.
    series: Vec<(Date, u64)>,
    /// What's counted, plural and lowercase, e.g. "page views".
    unit: &'static str,
) -> impl IntoView {
    let (Some(&(first, _)), Some(&(last, _))) = (series.first(), series.last()) else {
        return view! { <p class="chart-empty">"No data yet."</p> }.into_any();
    };
    let max = series.iter().map(|&(_, value)| value).max().unwrap_or(0);
    let top = nice_ceiling(max);
    let total: u64 = series.iter().map(|&(_, value)| value).sum();
    let name = format!(
        "{} {unit} from {}, up to {} a day",
        group_digits(total),
        short_range(first, last),
        group_digits(max),
    );
    let tip = move |date: Date, value: u64| format!("{date}: {} {unit}", group_digits(value));

    let columns = series
        .iter()
        .map(|&(date, value)| {
            // Percent of the plot's height.
            #[allow(clippy::cast_precision_loss)]
            let height = value as f64 / top as f64 * 100.0;
            view! {
                <div class="chart-column" title=tip(date, value)>
                    <div class="chart-bar" style:height=format!("{height:.1}%")></div>
                </div>
            }
        })
        .collect_view();

    let rows = series
        .iter()
        .rev()
        .map(|&(date, value)| {
            view! {
                <tr>
                    <td>{date.to_string()}</td>
                    <td>{group_digits(value)}</td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <figure class="chart">
            <div class="chart-plot" role="img" aria-label=name>
                <span class="chart-scale" aria-hidden="true">
                    {group_digits(top)}
                </span>
                <div class="chart-columns">{columns}</div>
            </div>
            <div class="chart-axis" aria-hidden="true">
                <span>{short_range(first, first)}</span>
                <span>{short_range(last, last)}</span>
            </div>
            <details class="chart-table">
                <summary>"Show as table"</summary>
                <table>
                    <thead>
                        <tr>
                            <th scope="col">"Day"</th>
                            <th scope="col">{capitalise(unit)}</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </details>
        </figure>
    }
    .into_any()
}

/// One row in a [`BarList`].
pub struct BarRow {
    pub label: String,
    /// Sets the bar's length.
    pub count: u64,
    /// What's printed at the end, e.g. "1,204" or "42%".
    pub value: String,
}

/// A titled list of items, biggest first, each with a bar as long as its
/// share of the biggest.
#[component]
pub fn BarList(title: &'static str, rows: Vec<BarRow>) -> impl IntoView {
    let max = rows.iter().map(|row| row.count).max().unwrap_or(0);
    let body = if rows.is_empty() {
        view! { <p class="chart-empty">"Nothing yet."</p> }.into_any()
    } else {
        view! {
            <ol class="bar-list">
                {rows
                    .into_iter()
                    .map(|row| {
                        #[allow(clippy::cast_precision_loss)]
                        let width = if max == 0 {
                            0.0
                        } else {
                            row.count as f64 / max as f64 * 100.0
                        };
                        let tip = format!("{}: {}", row.label, row.value);
                        view! {
                            <li title=tip>
                                <span class="bar-label">{row.label}</span>
                                <span class="bar-value">{row.value}</span>
                                <span class="bar-track" aria-hidden="true">
                                    <span
                                        class="bar-fill"
                                        style:width=format!("{width:.1}%")
                                    ></span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        }
        .into_any()
    };
    view! {
        <section class="bar-list-group">
            <h3>{title}</h3>
            {body}
        </section>
    }
}

/// A year of contributions as a grid of days: a column per week (Monday at
/// the top), each cell shaded by how many there were.
#[component]
pub fn ContributionCalendar(days: &'static [Contribution]) -> impl IntoView {
    let max = days.iter().map(|day| day.count).max().unwrap_or(0);
    let total: u64 = days.iter().map(|day| day.count).sum();
    let name = match (days.first(), days.last()) {
        (Some(first), Some(last)) => format!(
            "{} contributions from {}",
            group_digits(total),
            short_range(first.date, last.date)
        ),
        _ => "No contributions yet".to_owned(),
    };
    let cells = days
        .iter()
        .enumerate()
        .map(|(index, day)| {
            let noun = if day.count == 1 {
                "contribution"
            } else {
                "contributions"
            };
            // The first day starts its week's column at its own weekday.
            let row = (index == 0).then(|| (day.date.weekday() + 1).to_string());
            view! {
                <span
                    class="contribution"
                    data-level=level(day.count, max)
                    style:grid-row=row
                    title=format!("{} {noun} on {}", group_digits(day.count), day.date)
                ></span>
            }
        })
        .collect_view();
    view! {
        <figure class="contributions">
            <div class="contributions-scroll">
                <div class="contributions-grid" role="img" aria-label=name>
                    {cells}
                </div>
            </div>
            <figcaption class="contributions-key" aria-hidden="true">
                "Less"
                {(0..=4)
                    .map(|level| view! { <span class="contribution" data-level=level></span> })
                    .collect_view()}
                "More"
            </figcaption>
        </figure>
    }
}
