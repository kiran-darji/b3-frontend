//! Lays out the Experience timeline as a git-style graph: main-line jobs
//! share lane 0, and each job that ran alongside one gets a lane of its own
//! to the right, for as long as it overlaps the rows around it.
//!
//! The rows are the jobs in page order (newest end first). A branch that
//! has ended joins the main line again just above its own row (where it
//! ended) and splits off it below the last row it overlaps (where it
//! started); a current branch starts at its own dot. Joins and splits are
//! curves drawn in the gap below a row. When a branch splits off in the
//! same gap that the next one joins in, they share a lane: the split takes
//! the top half of the gap and the join the bottom half (the earlier one,
//! as time runs upwards), so the curves don't cross.

use crate::dates::Month;

/// What the layout needs to know about a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Whether the job ran alongside a main-line one.
    pub branch: bool,
    pub start: Month,
    /// `None` for a current job.
    pub end: Option<Month>,
}

/// Where a line starts in its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The top of the row (continuing from the row above).
    Top,
    /// The row's dot.
    Dot,
}

/// Where a line ends in its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// The row's dot.
    Dot,
    /// The top of the gap below the row, where a curve takes over.
    Gap,
    /// The bottom of the row (continuing into the row below).
    Bottom,
}

/// A straight piece of a lane within one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub lane: usize,
    pub from: From,
    pub to: To,
}

/// A curve in the gap below a row, from lane `from` at its top to lane
/// `to` at its bottom, over the gap or half of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Curve {
    pub from: usize,
    pub to: usize,
    pub part: Part,
}

/// How much of the gap below a row a curve takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Whole,
    Top,
    Bottom,
}

/// One job's part of the graph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// The lane the job's dot is in.
    pub lane: usize,
    pub lines: Vec<Line>,
    pub curves: Vec<Curve>,
}

impl Row {
    /// Whether anything is drawn in the gap below this row, so it needs
    /// one even as the last row.
    #[must_use]
    pub fn uses_gap(&self) -> bool {
        !self.curves.is_empty() || self.lines.iter().any(|line| line.to != To::Dot)
    }
}

/// The whole graph: one row per job, and how many lanes it is wide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub lanes: usize,
    pub rows: Vec<Row>,
}

/// Lay out jobs given in page order. Branches must come after a main-line
/// job whose dates cover theirs (the build checks this).
#[must_use]
pub fn layout(spans: &[Span]) -> Layout {
    let mut rows = vec![Row::default(); spans.len()];
    let mut lanes = 1;
    // The rows (including the gap above, for a join) each branch lane is
    // in use, so a later branch can reuse a lane once it's free.
    let mut taken: Vec<Vec<(usize, usize)>> = Vec::new();
    // The last row the main line reaches the bottom of, to meet a split.
    let mut main_until = None;

    for (row, span) in spans.iter().enumerate().filter(|(_, span)| span.branch) {
        let joins = span.end.is_some() && row > 0;
        // The last row that ended after this job started.
        let mut last = row;
        while spans
            .get(last + 1)
            .is_some_and(|next| next.end.is_none_or(|end| end > span.start))
        {
            last += 1;
        }
        let first = if joins { row - 1 } else { row };

        // A branch that joins the main line in the gap where the branch
        // above it splits off takes over that branch's lane.
        let handover = if joins {
            taken
                .iter()
                .position(|used| used.iter().any(|&(_, b)| b == row - 1))
        } else {
            None
        };
        let free = |used: &Vec<(usize, usize)>| used.iter().all(|&(a, b)| b < first || a > last);
        let lane = match handover.or_else(|| taken.iter().position(free)) {
            Some(index) => index + 1,
            None => {
                taken.push(Vec::new());
                taken.len()
            }
        };
        taken[lane - 1].push((first, last));
        lanes = lanes.max(lane + 1);

        rows[row].lane = lane;
        if joins {
            let above = &mut rows[row - 1];
            let part = if handover.is_some() {
                for curve in &mut above.curves {
                    if (curve.from, curve.to) == (lane, 0) {
                        curve.part = Part::Top;
                    }
                }
                Part::Bottom
            } else {
                Part::Whole
            };
            above.curves.push(Curve {
                from: 0,
                to: lane,
                part,
            });
        }
        for (index, part) in rows.iter_mut().enumerate().take(last + 1).skip(row) {
            let from = if index == row && !joins {
                From::Dot
            } else {
                From::Top
            };
            let to = if index == last { To::Gap } else { To::Bottom };
            part.lines.push(Line { lane, from, to });
        }
        rows[last].curves.push(Curve {
            from: lane,
            to: 0,
            part: Part::Whole,
        });
        main_until = main_until.max(Some(last));
    }

    // The main line: from the first main-line dot down to the last one, or
    // further, to the bottom of the lowest row a branch splits off in.
    let mut mains = spans
        .iter()
        .enumerate()
        .filter(|(_, span)| !span.branch)
        .map(|(row, _)| row);
    if let Some(first) = mains.next() {
        let last_dot = mains.next_back().unwrap_or(first);
        let last = main_until.map_or(last_dot, |until| until.max(last_dot));
        for (index, part) in rows.iter_mut().enumerate().take(last + 1).skip(first) {
            let from = if index == first { From::Dot } else { From::Top };
            let to = if index < last || Some(index) == main_until {
                To::Bottom
            } else {
                To::Dot
            };
            if (from, to) != (From::Dot, To::Dot) {
                part.lines.push(Line { lane: 0, from, to });
            }
        }
    }

    Layout { lanes, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(year: i32, month: u32) -> Month {
        Month { year, month }
    }

    fn main(start: Month, end: Option<Month>) -> Span {
        Span {
            branch: false,
            start,
            end,
        }
    }

    fn branch(start: Month, end: Option<Month>) -> Span {
        Span {
            branch: true,
            start,
            end,
        }
    }

    const fn line(lane: usize, from: From, to: To) -> Line {
        Line { lane, from, to }
    }

    const fn curve(from: usize, to: usize, part: Part) -> Curve {
        Curve { from, to, part }
    }

    #[test]
    fn main_line_only() {
        let spans = [
            main(month(2024, 1), None),
            main(month(2022, 1), Some(month(2023, 12))),
            main(month(2020, 1), Some(month(2021, 12))),
        ];
        let layout = layout(&spans);
        assert_eq!(layout.lanes, 1);
        let lines: Vec<_> = layout.rows.iter().map(|row| row.lines.clone()).collect();
        assert_eq!(
            lines,
            [
                vec![line(0, From::Dot, To::Bottom)],
                vec![line(0, From::Top, To::Bottom)],
                vec![line(0, From::Top, To::Dot)],
            ]
        );
        assert!(
            layout
                .rows
                .iter()
                .all(|row| row.curves.is_empty() && row.lane == 0)
        );
        assert!(!layout.rows[2].uses_gap());
    }

    #[test]
    fn single_job_has_no_line() {
        let layout = layout(&[main(month(2024, 1), None)]);
        assert!(layout.rows[0].lines.is_empty());
    }

    #[test]
    fn ended_branch_on_the_last_row_joins_above_and_splits_below() {
        // A degree with a placement year, the placement listed last.
        let spans = [
            main(month(2023, 10), None),
            main(month(2019, 9), Some(month(2023, 6))),
            branch(month(2021, 7), Some(month(2022, 7))),
        ];
        let layout = layout(&spans);
        assert_eq!(layout.lanes, 2);
        let [_, degree, placement] = &layout.rows[..] else {
            panic!()
        };
        assert_eq!(degree.curves, [curve(0, 1, Part::Whole)]);
        assert_eq!(placement.lane, 1);
        assert_eq!(placement.curves, [curve(1, 0, Part::Whole)]);
        assert_eq!(
            placement.lines,
            [line(1, From::Top, To::Gap), line(0, From::Top, To::Bottom)]
        );
        assert!(placement.uses_gap());
    }

    #[test]
    fn current_branch_starts_at_its_dot_and_runs_past_rows_it_overlaps() {
        let spans = [
            main(month(2024, 6), None),
            branch(month(2024, 10), None),
            main(month(2025, 2), Some(month(2025, 9))),
            main(month(2023, 10), Some(month(2024, 6))),
        ];
        let layout = layout(&spans);
        let rows = &layout.rows;
        assert!(rows[0].curves.is_empty());
        assert_eq!(rows[1].lines[0], line(1, From::Dot, To::Bottom));
        // Still going during the job that ended in 2025-09, then splits off.
        assert_eq!(rows[2].lines[0], line(1, From::Top, To::Gap));
        assert_eq!(rows[2].curves, [curve(1, 0, Part::Whole)]);
        assert!(rows[3].lines.iter().all(|line| line.lane == 0));
    }

    #[test]
    fn branch_joining_where_another_splits_shares_its_lane() {
        // A temporary role, then a voluntary one, both beside a main job.
        let spans = [
            main(month(2024, 6), None),
            branch(month(2025, 10), None),
            branch(month(2025, 2), Some(month(2025, 9))),
            main(month(2023, 10), Some(month(2024, 6))),
        ];
        let layout = layout(&spans);
        assert_eq!(layout.lanes, 2);
        let rows = &layout.rows;
        assert_eq!((rows[1].lane, rows[2].lane), (1, 1));
        // The voluntary role splits off (top half of the gap), after the
        // temporary one has joined back (bottom half).
        assert_eq!(rows[1].lines[0], line(1, From::Dot, To::Gap));
        assert_eq!(
            rows[1].curves,
            [curve(1, 0, Part::Top), curve(0, 1, Part::Bottom)]
        );
        assert_eq!(rows[2].lines[0], line(1, From::Top, To::Gap));
        assert_eq!(rows[2].curves, [curve(1, 0, Part::Whole)]);
    }

    #[test]
    fn branches_that_overlap_get_separate_lanes_and_later_ones_reuse_them() {
        let spans = [
            main(month(2010, 1), None),
            branch(month(2020, 1), None),
            branch(month(2019, 1), None),
            main(month(2000, 1), Some(month(2009, 12))),
            branch(month(2001, 1), Some(month(2002, 1))),
        ];
        let layout = layout(&spans);
        assert_eq!(layout.lanes, 3);
        let lanes: Vec<_> = layout.rows.iter().map(|row| row.lane).collect();
        assert_eq!(lanes, [0, 1, 2, 0, 1]);
    }
}
