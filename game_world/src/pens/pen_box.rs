//! A rotated rectangle on the ground (the stable or kennel pen). Pure: no physics, no camp code.

use glam::{Vec2, Vec3};

/// A flat box on the ground. `centre` is (x, z) in the world; `half` is the half size along the
/// pen's own x and z; `yaw` turns the pen with the same rule as `SettlementSite::local`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenBox {
    centre: Vec2,
    half: Vec2,
    yaw: f32,
}

impl PenBox {
    pub fn new(centre: Vec2, half: Vec2, yaw: f32) -> Self {
        Self { centre, half, yaw }
    }

    /// True when a world point is inside the box. Height (y) is ignored.
    pub fn contains(&self, p: Vec3) -> bool {
        // Inverse of `SettlementSite::local`: world offset turned back by -yaw.
        let dx = p.x - self.centre.x;
        let dz = p.z - self.centre.y;
        let c = self.yaw.cos();
        let s = self.yaw.sin();
        let local_x = c * dx - s * dz;
        let local_z = s * dx + c * dz;
        local_x.abs() <= self.half.x && local_z.abs() <= self.half.y
    }
}
