//! Job board test flags (R60-05): `--job-tab=quick|field|radio` and `--job-demo`.
//!
//! Only the parser lives here. The screen and the demo jobs are applied in R60-06 and R60-07.

/// The Job Board tab a picture run opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobTabFlag {
    Quick,
    Field,
    Radio,
}

/// Parses `quick`, `field` or `radio` (case-insensitive). Anything else is `None`.
pub fn parse_job_tab(raw: &str) -> Option<JobTabFlag> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "quick" => Some(JobTabFlag::Quick),
        "field" => Some(JobTabFlag::Field),
        "radio" => Some(JobTabFlag::Radio),
        _ => None,
    }
}
