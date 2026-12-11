//! Riding a raft or skiff (V6-WIRE). E at a raft in reach gets on; the move keys steer; E gets off.
//! The raft carries the player: the player's x/z follow the raft every frame.

use game_player::Riding;
use game_player::rafts::RaftControls;
use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::app::state::ActorsState;
use crate::rafts::RaftWorld;

/// The raft closest to the player that is within its get-in range, if any.
pub fn nearest_in_reach(rafts: &RaftWorld, xz: Vec2) -> Option<String> {
    rafts
        .rafts
        .iter()
        .filter_map(|r| {
            let d = r.pos.distance(xz);
            (d <= r.kind.tuning(&rafts.cfg).get_in_range_m).then(|| (d, r.id.clone()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// The E prompt for rafts: get on one in reach, or get off the one ridden. Call only when no other
/// prompt is up and the player is not in a car. Sets `car_prompt` and acts on `pressed`.
pub fn raft_enter_prompt(actors: &mut ActorsState, ppos: Vec3, pressed: bool, car_prompt: &mut Option<String>) {
    if let Some(id) = actors.riding.raft_id().map(str::to_string) {
        *car_prompt = Some("[E] Get off raft".to_string());
        if pressed {
            // Put the player on the water side of the raft, a little off its hull
            if let Some(p) = actors.rafts.pos_of(&id) {
                actors.player.x = p.x + 2.5;
                actors.player.z = p.y;
            }
            actors.riding = Riding::None;
            *car_prompt = None;
        }
        return;
    }
    let xz = Vec2::new(ppos.x, ppos.z);
    if nearest_in_reach(&actors.rafts, xz).is_none() {
        return;
    }
    *car_prompt = Some("[E] Get on raft".to_string());
    if pressed && let Some(id) = nearest_in_reach(&actors.rafts, xz) {
        actors.riding = Riding::Raft(id);
        *car_prompt = None;
    }
}

/// Steps the raft the player rides with the move keys and carries the player along.
/// Returns true while the player rides a raft (the caller then skips the boat steps).
pub fn step_raft_rider(actors: &mut ActorsState, lake: Option<&LakeLayout>, move_vec: Vec2, dt: f32) -> bool {
    let Some(id) = actors.riding.raft_id().map(str::to_string) else {
        return false;
    };
    let Some(lake) = lake else {
        return true;
    };
    // Same keys as the rower: forward is up, turn follows the x axis
    let controls = RaftControls { throttle: -move_vec.y, turn: move_vec.x };
    let is_water = |p: Vec2| lake.depth_at(p) > 0.5;
    if actors.rafts.drive(&id, controls, dt, &is_water).is_none() {
        // The raft is gone (a bad save): get off
        actors.riding = Riding::None;
        return false;
    }
    if let Some(p) = actors.rafts.pos_of(&id) {
        actors.player.x = p.x;
        actors.player.z = p.y;
    }
    true
}
