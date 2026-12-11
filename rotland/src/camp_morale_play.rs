//! V10 N3: camp member morale. Each frame it syncs the roster, applies job speed and runs
//! the dawn night report through the camp director (game::morale, see morale/link.rs).

use crate::app::state::{ActorsState, PlaySide};

/// Runs once per frame while a camp exists.
pub fn update(play: &mut PlaySide, actors: &mut ActorsState) {
    let day = play.clock.day;
    let hour = play.hour;
    let Some(npcs) = actors.camp_npcs.as_mut() else {
        return;
    };
    let Some(play_state) = play.play.as_ref() else {
        return;
    };
    let beds = npcs.director.residents().len() as u32;
    let comfort = play_state.camp.upgrades.walls_level > 0;
    let attacked = play_state.camp.nights.attack_active();
    npcs.director.morale_note_attack(attacked);
    npcs.director.morale_tick(day, hour, beds, comfort);
}
