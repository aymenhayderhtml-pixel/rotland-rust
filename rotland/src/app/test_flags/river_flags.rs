//! `--boat=river` and `--boat=riverrow` (R50-08): picture spots at the river boat on the mire_creek
//! stretch. `river` stands on the dry bank beside it; `riverrow` also seats the player in it.

use engine::Gpu;
use game::{Riding, boats::{RIVER_BOAT_ID, is_river}};
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState, SessionState, WorldState};
use crate::boat_ride::{rower_yaw, seat_position};
use crate::boat_river::{exit_point, yaw_for_direction};

use super::boat::BoatFlag;
use super::tp::teleport_player_and_stream;

/// Applies `--boat=river` or `--boat=riverrow`. Logs and does nothing when the river boat is missing.
pub(super) fn apply_river_flag(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: BoatFlag,
) {
    let Some(wgen) = world.world_gen.clone() else {
        return;
    };
    let Some(bw) = actors.boats.as_ref() else {
        return;
    };
    let (Some(idx), Some(reach)) = (bw.river_index(), bw.river.as_ref()) else {
        log::warn!("--boat={}: this world has no river boat", flag.key());
        return;
    };
    let boat = bw.boats[idx].clone();
    debug_assert!(is_river(&boat.id));
    let cfg = *bw.cfg();
    let (stand, _dry) = exit_point(&boat, &wgen, &reach.cfg, &cfg);
    let to_boat = boat.pos - stand;
    let yaw = yaw_for_direction(to_boat.normalize_or_zero());
    log::info!(
        "--boat={}: player on the bank at ({:.1}, {:.1}), river boat at ({:.1}, {:.1})",
        flag.key(),
        stand.x,
        stand.y,
        boat.pos.x,
        boat.pos.y
    );
    if flag == BoatFlag::River {
        teleport_player_and_stream(gpu, render, world, actors, session, stand, yaw);
        return;
    }
    // riverrow: the river boat's own position, seated (the rowing pose and camera show)
    teleport_player_and_stream(gpu, render, world, actors, session, boat.pos, yaw);
    let water = actors.boats.as_ref().map_or(0.0, |b| b.river_level);
    let seat = seat_position(&boat, &cfg, water);
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = seat;
        p.yaw = rower_yaw(&boat);
        p.velocity = Vec3::ZERO;
    }
    actors.riding = Riding::Boat(RIVER_BOAT_ID.to_string());
}
