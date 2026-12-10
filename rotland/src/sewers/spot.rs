//! Where the player stands for the sewer spots: `manhole` is on the street in front of the
//! manhole, facing it; `junction` is in the main junction room and `pump` in the pump room, facing
//! along the hall direction (data/sewers.json `game`).

use glam::{Vec2, Vec3};
use world::sewers::{yaw_facing_xz, SpaceKind};

use super::SewersWorld;

/// A spot in the sewers' picture set. Parsed from `--sewers=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SewerSpot {
    Manhole,
    Junction,
    Pump,
}

impl SewerSpot {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "manhole" | "outside" | "entrance" => Some(Self::Manhole),
            "junction" | "inside" | "hall" => Some(Self::Junction),
            "pump" => Some(Self::Pump),
            _ => None,
        }
    }
}

/// Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
/// inside the sewers (the floor is looked for under it); None for the manhole, which stands outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SewerSpotPose {
    pub xz: Vec2,
    pub yaw: f32,
    pub probe: Option<Vec3>,
}

impl SewersWorld {
    /// The pose of a spot in the world.
    pub fn spot_pose(&self, spot: SewerSpot) -> Option<SewerSpotPose> {
        match spot {
            SewerSpot::Manhole => {
                let back = self.game().entrance_spot_m;
                let at = self.site.to_world(Vec3::new(0.0, 0.0, -back));
                Some(SewerSpotPose {
                    xz: Vec2::new(at.x, at.z),
                    yaw: yaw_facing_xz(0.0, back),
                    probe: None,
                })
            }
            SewerSpot::Junction => self.room_pose(&self.game().hall_space),
            SewerSpot::Pump => {
                let pump = self.layout().of_kind(SpaceKind::Pump).first().copied()?;
                let id = self.layout().spaces()[pump].id.clone();
                self.room_pose(&id)
            }
        }
    }

    /// A pose in the middle of a space, one metre above its floor, facing the hall direction.
    fn room_pose(&self, space_id: &str) -> Option<SewerSpotPose> {
        let part = self.layout().space_index(space_id)?;
        let space = &self.layout().spaces()[part];
        let c = space.centre();
        let at = self.site.to_world(Vec3::new(c.x, space.min.y + 1.0, c.z));
        let facing = Vec3::from_array(self.game().hall_facing);
        Some(SewerSpotPose { xz: Vec2::new(at.x, at.z), yaw: yaw_facing_xz(facing.x, facing.z), probe: Some(at) })
    }
}
