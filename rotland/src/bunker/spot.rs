//! Where the player stands for the bunker spots: `hatch` is on the ground in front of the hatch,
//! facing it; `hall` is on the level 0 hall floor, facing along the hall (data/bunker.json `game`).

use glam::{Vec2, Vec3};

use super::BunkerWorld;

/// A spot in the bunker's picture set. Parsed from `--bunker=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BunkerSpot {
    Hatch,
    Hall,
}

impl BunkerSpot {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "hatch" | "outside" | "entrance" => Some(Self::Hatch),
            "hall" | "inside" => Some(Self::Hall),
            _ => None,
        }
    }
}

/// Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
/// inside the bunker (the floor is looked for under it); None for the hatch, which stands outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BunkerSpotPose {
    pub xz: Vec2,
    pub yaw: f32,
    pub probe: Option<Vec3>,
}

impl BunkerWorld {
    /// The pose of a spot in the world.
    pub fn spot_pose(&self, spot: BunkerSpot) -> Option<BunkerSpotPose> {
        match spot {
            BunkerSpot::Hatch => {
                let back = self.game().entrance_spot_m;
                let at = self.site.to_world(Vec3::new(0.0, 0.0, -back));
                Some(BunkerSpotPose {
                    xz: Vec2::new(at.x, at.z),
                    yaw: yaw_facing_xz(0.0, back),
                    probe: None,
                })
            }
            BunkerSpot::Hall => {
                let part = self.layout.space_index(&self.game().hall_space)?;
                let space = &self.layout.spaces()[part];
                let c = space.centre();
                let at = self.site.to_world(Vec3::new(c.x, space.min.y + 1.0, c.z));
                let facing = Vec3::from_array(self.game().hall_facing);
                Some(BunkerSpotPose { xz: Vec2::new(at.x, at.z), yaw: yaw_facing_xz(facing.x, facing.z), probe: Some(at) })
            }
        }
    }
}

/// The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).
/// Facing east (+X) is yaw -PI/2.
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}
