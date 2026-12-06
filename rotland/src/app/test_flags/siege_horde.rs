//! R81 scene helper: spawns `setup.siege_count` zombies arriving from several sides around camp.

use std::f32::consts::TAU;

use game::camp_nights::wall_attack_spot;
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};

const SECTORS: usize = 6; // new: DECISIONS 2026-12-06 (6 arrival directions around camp)
const MIN_SPAWN_M: f32 = 45.0; // new: DECISIONS 2026-12-06 (start outside far-LOD enterDistanceM)
const MAX_SPAWN_M: f32 = 95.0; // new: DECISIONS 2026-12-06 (arrive in waves over ~30 s)
const BRUTE_EVERY: usize = 25; // new: DECISIONS 2026-12-06 (about 4 brutes in 100 attackers)

/// Spawns `count` night siege attackers on `SECTORS` sides around camp and starts the siege.
pub(super) fn apply_siege_horde(
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    count: usize,
) {
    let Some(wgen) = world.world_gen.as_ref() else {
        return;
    };
    let Some(site) = wgen.settlements().first().cloned() else {
        return;
    };
    let (Some(play_state), Some(zombies)) = (play.play.as_mut(), actors.zombies.as_mut()) else {
        return;
    };
    let wall_radius = play_state
        .camp
        .upgrade_view
        .guard_inputs()
        .map_or(20.0, |(layout, _)| layout.wall_radius); // data: camp_layout.json wallRadius
    let spot_out = play_state.camp.nights.config().attack_spot_out_m;

    let mut ids = Vec::with_capacity(count);
    for i in 0..count {
        let sector = i % SECTORS;
        let slot = i / SECTORS;
        let per_sector = (count / SECTORS).max(1);
        let base_angle = sector as f32 * (TAU / SECTORS as f32);
        let spread = ((slot % 5) as f32 - 2.0) * 0.14;
        let angle = base_angle + spread;
        let t = (slot as f32 + 0.5) / per_sector as f32;
        let dist = MIN_SPAWN_M + (MAX_SPAWN_M - MIN_SPAWN_M) * t.clamp(0.0, 1.0);
        let x = site.center.x + angle.cos() * dist;
        let z = site.center.z + angle.sin() * dist;
        let y = world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| wgen.height(x, z));
        let pos = Vec3::new(x, y, z);
        let kind = if i % BRUTE_EVERY == 0 {
            "brute".to_string()
        } else {
            play_state.pick_core_zombie_kind(true).to_string()
        };
        if let Some(id) = zombies.spawn_kind(&kind, pos) {
            if let Some(zb) = zombies.list.iter_mut().find(|zb| zb.id == id) {
                let spot = wall_attack_spot(site.center, site.yaw, wall_radius, pos, spot_out);
                zb.brain.bang_at(spot);
            }
            ids.push(id);
        }
    }
    play_state.camp.nights.set_test_mode(true);
    play_state
        .camp
        .nights
        .start_siege_with_attackers(play.clock.day, play.hour, ids);
}
