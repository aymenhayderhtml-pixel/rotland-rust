//! Where the New Halden manhole sits. The sewers are built in their own local frame (manhole floor
//! at the origin); [`SewerSite`] turns that into world metres. The manhole uses the city street
//! nearest the city centre, so it is always in the New Halden streets.

use glam::{Vec2, Vec3};

use super::config::SewersConfig;
use crate::city::CityLayout;

/// Placement of the manhole: its world position (y = street height there) and the yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SewerSite {
    pub origin: Vec3,
    pub yaw: f32,
}

impl SewerSite {
    /// Sewers-local metres to world. Forward is `(-sin yaw, -cos yaw)` (AGENTS.md rule 5), so
    /// local +X points that way.
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let x = -s * local.x + c * local.z;
        let z = -c * local.x - s * local.z;
        self.origin + Vec3::new(x, local.y, z)
    }

    /// World metres to sewers-local (the inverse of `to_world`).
    pub fn to_local(&self, world: Vec3) -> Vec3 {
        let d = world - self.origin;
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(-s * d.x - c * d.z, d.y, c * d.x - s * d.z)
    }
}

/// The placed sewers: its layout data and where the manhole stands. Stored once on the world
/// generator.
#[derive(Debug, Clone)]
pub struct SewerPlacement {
    pub cfg: SewersConfig,
    pub site: SewerSite,
}

/// The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}

/// Places the manhole on the street segment nearest the city centre.
///
/// None when the city has no street, or when the nearest street is farther than
/// `site.cityMaxDistM` from the centre (the manhole must be in New Halden, not on its edge).
pub fn place_in_city(
    cfg: &SewersConfig,
    city: &CityLayout,
    ground: impl Fn(f32, f32) -> f32,
) -> Option<SewerSite> {
    let centre = city.origin + Vec2::splat(city.size * 0.5);
    let (street, dist) = city
        .streets
        .iter()
        .filter(|s| !s.blocked)
        .map(|s| (s, ((s.a + s.b) * 0.5).distance(centre)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    if dist > cfg.site.city_max_dist_m {
        return None;
    }
    let at = (street.a + street.b) * 0.5;
    let dir = (street.b - street.a).normalize_or_zero();
    Some(SewerSite {
        origin: Vec3::new(at.x, ground(at.x, at.y), at.y),
        yaw: yaw_facing_xz(dir.x, dir.y),
    })
}
