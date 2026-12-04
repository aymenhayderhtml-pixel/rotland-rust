//! R59-07: the "Hold E: revive <name>" prompt beside a downed recruit, and the E hold that revives it.

use engine::Input;
use game::guild::companion::CompanionAnim;

use super::super::frame_recruit_revive::advance_hold;
use super::super::frame_team::planar_dist;
use super::super::state::{ActorsState, PlaySide, UiState};
use super::focus::Focus;

/// Shows the revive prompt beside a downed hired recruit and revives it once E is held long enough.
pub(super) fn recruit_revive_block(
    input: &Input,
    dt: f32,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &UiState,
    focus: &Focus,
) {
    let PlaySide {
        play: play_state,
        companions,
        team,
        ..
    } = play;
    let blocked = ui.screen_open()
        || ui.e_used
        || actors.downed.is_down()
        || focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || focus.car_prompt.is_some()
        || focus.corpse_prompt.is_some();
    let player = actors.player_ctrl.as_ref().map(|p| p.position);
    let (Some(pl), Some(squad), Some(player)) = (play_state.as_mut(), companions.as_mut(), player)
    else {
        team.recruit_revive = None;
        return;
    };
    let reach = squad.config().recruit_revive_reach_m; // data: companions.json recruitReviveReachM
    let target = team
        .figures
        .iter()
        .filter(|f| f.draw.anim == CompanionAnim::Downed)
        .filter(|f| planar_dist(f.draw.position, player) <= reach)
        .min_by(|a, b| {
            planar_dist(a.draw.position, player).total_cmp(&planar_dist(b.draw.position, player))
        })
        .map(|f| (f.draw.id.clone(), f.draw.name.clone()));
    let Some((id, name)) = target.filter(|_| !blocked && !pl.has_prompt()) else {
        team.recruit_revive = None;
        return;
    };

    pl.set_prompt(format!("Hold E: revive {name}"));
    let held = input.held(ui.keys.interact);
    let need = actors.downed.machine.config().revive_seconds; // data: downed.json reviveSeconds
    if let Some(done) = advance_hold(&mut team.recruit_revive, &id, held, dt, need) {
        let mut events = Vec::new();
        if squad.revive(&done, &mut events) {
            pl.show_toast(format!("Revived {name}"));
        }
    }
}
