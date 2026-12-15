//! Using a crafted raft kit: floats a cargo raft or skiff on the water in front of the player.
//! The heading follows the player's yaw (AGENTS rule 5).

use game_player::rafts::RaftKind;
use glam::Vec2;

use crate::app::state::{ActorsState, PlaySide, WorldState};

/// The item a raft kind is crafted as.
pub fn kit_item(kind: RaftKind) -> &'static str {
    match kind {
        RaftKind::Cargo => "cargo_raft",
        RaftKind::Skiff => "skiff",
    }
}

/// How far in front of the player the raft lands.
// new: DECISIONS 2026-12-11 (V10 RD: 2 m ahead is already inside the 2.5 m get-in range)
pub const PLACE_AHEAD_M: f32 = 2.0;

pub fn place_raft(play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState, kind: RaftKind) {
    let (Some(play_state), Some(p)) = (play.play.as_mut(), actors.player_ctrl.as_ref()) else {
        return;
    };
    let item = kit_item(kind);
    if !play_state.inventory.has(item, 1) {
        return;
    }
    let Some(lake) = world.world_gen.as_ref().and_then(|g| g.lake()) else {
        play_state.show_toast("No water here".into());
        return;
    };
    let facing = game::yaw_forward(p.yaw);
    let spot = Vec2::new(
        p.position.x + facing.x * PLACE_AHEAD_M,
        p.position.z + facing.z * PLACE_AHEAD_M,
    );
    if lake.depth_at(spot) <= 0.5 {
        play_state.show_toast("Stand at the water edge, facing the water".into());
        return;
    }
    let yaw = p.yaw;
    play_state.inventory.remove(item, 1);
    play_state.hotbar.on_inventory_changed(&play_state.inventory);
    actors.rafts.spawn_next(kind, spot, yaw);
    play_state.show_toast("Raft floated. Press E to get on".into());
}
