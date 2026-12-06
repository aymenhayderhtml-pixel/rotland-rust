//! R93 scene setup `wild_spawn`: puts animals and zombies in lines in front of the player.

use glam::Vec3;

use crate::app::state::{ActorsState, WorldState};
use crate::scene::setup::{WildSpawnGroup, WildSpawnSetup};


/// Ground spots for one group: `count` points in a line, centred on `offsetM` from the player.
fn group_spots(player: Vec3, yaw: f32, g: &WildSpawnGroup, world: &WorldState) -> Vec<Vec3> {
    let ahead = game::yaw_forward(yaw);
    let side = game::yaw_right(yaw);
    let spread = g.spread_m.unwrap_or(0.0);
    let n = g.count as f32;
    (0..g.count)
        .map(|i| {
            let along_side = g.offset_m[0] + (i as f32 - (n - 1.0) / 2.0) * spread;
            let p = player + ahead * g.offset_m[1] + side * along_side;
            let y = world.physics.ground_height(p.x, p.z).unwrap_or_else(|| world.height(p.x, p.z));
            Vec3::new(p.x, y, p.z)
        })
        .collect()
}

/// Spawns every group of `ws` in front of the player (animals as herds when a group has 2+).
pub fn apply_wild_spawn(actors: &mut ActorsState, world: &WorldState, ws: &WildSpawnSetup) {
    let Some(pc) = actors.player_ctrl.as_ref() else { return };
    let (pos, yaw) = (pc.position, pc.yaw);
    for g in &ws.animals {
        let spots = group_spots(pos, yaw, g, world);
        if let Some(w) = actors.wildlife.as_mut() {
            w.sim.spawn_herd_at(&g.id, &spots);
        }
    }
    for g in &ws.zombies {
        let spots = group_spots(pos, yaw, g, world);
        if let Some(zombies) = actors.zombies.as_mut() {
            for spot in spots {
                zombies.spawn_kind(&g.id, spot);
            }
        }
    }
}
