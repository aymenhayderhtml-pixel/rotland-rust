//! Sleeping zombie groups in one New Halden subway tunnel (R46b). Pure: built from `SubwayTunnel`.
//!
//! One group per `tunnels.zombieFractions` entry (3 by default), placed on the tunnel floor. The
//! counts and the wake height live in `data/poi.json` under ids `metro_tunnel_<tunnel>_<n>`.
//! The group struct is the R46a one (`subway_zombies.rs`).

use glam::{Vec2, Vec3};

use crate::metro::subway_loot::facing_yaw;
use crate::metro::subway_zombies::SubwayZombieGroup;
use crate::metro::tunnel::{SubwayTunnel, point_at_fraction, tunnel_length_m};

/// Spawn points across the bore, in the tunnel frame: `(along, lateral)` metres from the group
/// centre. Lateral `+` is the walkway side, `-` the far wall. Points alternate along the tunnel.
// new: DECISIONS 2026-11-28 (4 points across the bore, along +/-1.0 m, lateral +/-2.0 and +/-0.7)
const SPAWN_POINTS: [(f32, f32); 4] = [(-1.0, -2.0), (1.0, -0.7), (-1.0, 0.7), (1.0, 2.0)];

/// The sleeping groups of one tunnel, in `zombieFractions` order.
pub fn tunnel_zombie_groups(t: &SubwayTunnel) -> Vec<SubwayZombieGroup> {
    let total = tunnel_length_m(t);
    t.data
        .zombie_fractions
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            let position = point_at_fraction(t, f);
            let ahead = point_at_fraction(t, (total * f + 1.0).min(total) / total);
            let yaw = facing_yaw(xz(position), xz(ahead));
            let dir = (xz(ahead) - xz(position)).normalize_or_zero();
            // Walkway side: the same rule as the tunnel runs (lateral `+` has world z >= 0).
            let mut side = Vec2::new(-dir.y, dir.x);
            if side.y < 0.0 {
                side = -side;
            }
            SubwayZombieGroup {
                id: format!("metro_tunnel_{}_{}", t.id, i + 1),
                position,
                yaw,
                spawn_offsets: SPAWN_POINTS
                    .iter()
                    .map(|&(along, lat)| marker_for(yaw, dir * along + side * lat))
                    .collect(),
            }
        })
        .collect()
}

/// The marker a consumer must store so that `Quat::from_rotation_y(yaw) * marker` gives the world
/// XZ offset `o` (the POI manager rotates markers by the site yaw, as the station groups need).
fn marker_for(yaw: f32, o: Vec2) -> Vec3 {
    let (s, c) = yaw.sin_cos();
    Vec3::new(c * o.x - s * o.y, 0.0, s * o.x + c * o.y)
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
