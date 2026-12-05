//! `--job-demo`: accepts the first offered radio call so a picture run has one on the list (test only).

use crate::camp::Camp;

/// Accepts the first offered call. Does nothing once a call is accepted, so it can run every frame.
pub fn apply_job_demo(camp: &mut Camp) {
    if !camp.distress.accepted().is_empty() {
        return;
    }
    let Some(first) = camp.distress.offers().first().map(|c| c.id.clone()) else {
        return;
    };
    camp.accept_distress(&first);
}
