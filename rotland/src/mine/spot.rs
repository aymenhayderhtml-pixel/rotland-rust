//! Where the player stands for the mine spots (MINE-2B/MINE-4C): `entrance` is on the pad in front
//! of the mouth, facing it; `hall` is in the level 1 hall, facing along the hall; `drift` is in the
//! drift that ends at a node, off the rails, looking at the node (data/mine.json `game`).

use glam::{Vec2, Vec3};
use world::mine::{tunnel_ends, MineConfig, MineSite};

use super::MineGame;

/// A spot in the mine's picture set. Parsed from `--mine=` or the scene key `mine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MineSpot {
    Entrance,
    Hall,
    Drift,
}

impl MineSpot {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "entrance" => Some(Self::Entrance),
            "hall" => Some(Self::Hall),
            "drift" => Some(Self::Drift),
            _ => None,
        }
    }
}

/// Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
/// inside the mine (the floor is looked for under it); None for the entrance, which stands on the pad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotPose {
    pub xz: Vec2,
    pub yaw: f32,
    pub probe: Option<Vec3>,
}

/// The local (mine-metre) position and the facing direction of a spot.
pub fn local_spot(spot: MineSpot, cfg: &MineConfig, game: &MineGame) -> Option<(Vec3, Vec3)> {
    match spot {
        MineSpot::Entrance => {
            let at = Vec3::new(game.entrance_spot_m, 0.0, 0.0);
            Some((at, -at))
        }
        MineSpot::Hall => {
            let node = cfg.nodes.iter().find(|n| n.id == game.hall_node)?;
            Some((Vec3::from_array(node.pos), Vec3::from_array(game.hall_facing)))
        }
        MineSpot::Drift => {
            // The tunnel that ends at the node: stand back along it, beside the rails, looking at it.
            let node = cfg.nodes.iter().find(|n| n.id == game.drift_node)?;
            let end = Vec3::from_array(node.pos);
            let t = (0..cfg.tunnels.len()).find(|&t| {
                let (a, b) = tunnel_ends(cfg, t);
                a == end || b == end
            })?;
            let (a, b) = tunnel_ends(cfg, t);
            let other = if a.distance(end) < b.distance(end) { b } else { a };
            let along = (end - other).normalize_or(Vec3::X);
            let side = Vec3::new(-along.z, 0.0, along.x);
            let at = end - along * game.drift_back_m + side * game.drift_side_m;
            Some((at, along))
        }
    }
}

/// The pose of a spot in the world.
pub fn pose(spot: MineSpot, cfg: &MineConfig, game: &MineGame, site: &MineSite) -> Option<SpotPose> {
    let (local, facing) = local_spot(spot, cfg, game)?;
    let at = site.to_world(local);
    let ahead = site.to_world(local + facing);
    let dir = ahead - at;
    Some(SpotPose {
        xz: Vec2::new(at.x, at.z),
        yaw: yaw_facing_xz(dir.x, dir.z),
        probe: matches!(spot, MineSpot::Hall | MineSpot::Drift).then_some(at),
    })
}

/// The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).
/// Facing east (+X) is yaw -PI/2.
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}
