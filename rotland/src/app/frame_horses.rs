//! Wild horse herds per frame (R51-06a): gives the herds the player's state and the ground, then
//! the renderer draws `HorseView` (render_frame).

use super::state::{ActorsState, WorldState};
use crate::horse_view::PlayerHorseState;

/// Steps the wild herds. Does nothing until the world and the horse view exist.
pub(super) fn step_horses(dt: f32, actors: &mut ActorsState, world: &WorldState) {
    let Some(view) = actors.horses.as_mut() else { return };
    let Some(wgen) = world.world_gen.as_deref() else { return };
    let pc = actors.player_ctrl.as_ref().map_or_else(PlayerHorseState::default, |p| PlayerHorseState {
        crouch: p.crouching,
        sprint: p.is_sprinting,
        speed: p.horizontal_speed(),
    });
    let ground = |x: f32, z: f32| world.height(x, z);
    view.update(dt, actors.player, pc, wgen, &ground);
}
