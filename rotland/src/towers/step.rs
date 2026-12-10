//! The per-frame radio tower step (V10 W5 W7): build once from the world seed, add the leg
//! colliders, then reveal the map fog and add the map marker for each new climb.

use crate::app::state::{PlaySide, WorldState};

/// Steps the radio towers. Wired in `app/frame_sim.rs`.
pub fn step(world: &mut WorldState, play: &mut PlaySide) {
    if let Some(world_gen) = world.world_gen.as_deref() {
        play.towers.ensure_built(world_gen);
    }
    play.towers.ensure_colliders(&mut world.physics);
    if play.play.is_none() {
        return;
    }
    let pending = play.towers.take_pending();
    if pending.is_empty() {
        return;
    }
    let radius = play.towers.reveal_radius();
    let label = play.towers.marker_label().to_string();
    let color = game::PinColor::parse(play.towers.marker_color()).unwrap_or(game::PinColor::Yellow);
    if let Some(play_state) = play.play.as_mut() {
        for at in pending {
            let cells = game::towers::reveal_tower_fog(&mut play_state.map.explore, at, radius);
            play_state.map_pins.add_pin(at, color, &label);
            play_state.show_toast(format!("Radio tower climbed: {cells} map cells revealed"));
        }
    }
}
