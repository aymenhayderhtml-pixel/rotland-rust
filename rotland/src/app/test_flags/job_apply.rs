//! `--job-demo`: accepts one radio call and one guild Explore and one Clear task so a picture run
//! has them on the list and on the map (test only).

use game::guild::GuildTaskKind;

use crate::camp::Camp;

/// Accepts the first offered call and the first offered Explore and Clear guild tasks.
/// Each one is skipped once that kind is accepted, so it can run every frame.
pub fn apply_job_demo(camp: &mut Camp) {
    if camp.distress.accepted().is_empty()
        && let Some(first) = camp.distress.offers().first().map(|c| c.id.clone())
    {
        camp.accept_distress(&first);
    }
    accept_first_guild(camp, |k| matches!(k, GuildTaskKind::Explore { .. }));
    accept_first_guild(camp, |k| matches!(k, GuildTaskKind::Clear { .. }));
}

/// Accepts the first offered guild task whose kind matches, unless one of that kind is active.
fn accept_first_guild(camp: &mut Camp, wanted: impl Fn(&GuildTaskKind) -> bool) {
    let board = camp.guild.manager().board();
    if board.active().iter().any(|t| wanted(&t.kind)) {
        return;
    }
    let Some(id) = board.offered().iter().find(|t| wanted(&t.kind)).map(|t| t.id.clone()) else {
        return;
    };
    let _ = camp.guild.manager_mut().accept_task(&id);
}
