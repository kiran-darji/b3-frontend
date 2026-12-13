//! Job history for the Experience page, generated at build time by
//! `build/jobs.rs` from the Markdown files in `content/jobs/`. See the
//! README for how to add a job.

use crate::dates::Month;

/// One job. `html` is the description of the role, already rendered from
/// Markdown.
pub struct Job {
    /// From the file name; the job's element id is `job_<slug>`.
    pub slug: &'static str,
    pub title: &'static str,
    pub company: &'static str,
    pub location: Option<&'static str>,
    pub start: Month,
    /// `None` for a current job.
    pub end: Option<Month>,
    /// Drafts only exist in debug builds (`just serve`).
    pub draft: bool,
    pub html: &'static str,
}

// Defines `pub static JOBS: &[Job]`: current jobs first, then by end month,
// most recent first (as on a CV).
include!(concat!(env!("OUT_DIR"), "/jobs.rs"));

impl Job {
    /// e.g. "Mar 2022 – Present" or "Jun 2019 – Feb 2022".
    #[must_use]
    pub fn dates(&self) -> String {
        let end = self
            .end
            .map_or_else(|| "Present".to_owned(), Month::short_label);
        format!("{} – {end}", self.start.short_label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn job(start: Month, end: Option<Month>) -> Job {
        Job {
            slug: "slug",
            title: "Title",
            company: "Company",
            location: None,
            start,
            end,
            draft: false,
            html: "",
        }
    }

    #[test]
    fn most_recent_first_and_ends_after_starts() {
        // A current job ends after any month.
        let order = |job: &Job| (job.end.is_none(), job.end, job.start);
        assert!(
            JOBS.windows(2)
                .all(|pair| order(&pair[0]) >= order(&pair[1]))
        );
        for job in JOBS {
            assert!(job.end.is_none_or(|end| end >= job.start), "{}", job.slug);
        }
    }

    #[test]
    fn formats_dates() {
        let mar_2022 = Month {
            year: 2022,
            month: 3,
        };
        let feb_2024 = Month {
            year: 2024,
            month: 2,
        };
        assert_eq!(job(mar_2022, None).dates(), "Mar 2022 – Present");
        assert_eq!(job(mar_2022, Some(feb_2024)).dates(), "Mar 2022 – Feb 2024");
    }
}
