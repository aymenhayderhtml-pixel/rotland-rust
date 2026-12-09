//! Where the hospital stands (V10 W4A): a seeded spot just outside one town, on the ground.
//! Local metres: the entrance's street face is x = 0, the building runs toward +X, y = 0 is the
//! ground at the origin. `HospitalSite` turns that into world metres like `MineSite` does.

use glam::{Vec2, Vec3};

use super::config::HospitalConfig;
use crate::biome::BiomeId;
use crate::random::DotnetRandom;
use crate::towns::TownSite;

/// Placement of the hospital: the street door's world position and the yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HospitalSite {
    pub origin: Vec3,
    pub yaw: f32,
    /// The town's biome, used by the loot spots inside.
    pub biome: BiomeId,
}

impl HospitalSite {
    /// Hospital-local metres to world (forward is `(-sin yaw, -cos yaw)`, AGENTS.md rule 5).
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let x = -s * local.x + c * local.z;
        let z = -c * local.x - s * local.z;
        self.origin + Vec3::new(x, local.y, z)
    }

    /// World metres to hospital-local (the inverse of `to_world`).
    pub fn to_local(&self, world: Vec3) -> Vec3 {
        let d = world - self.origin;
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(-s * d.x - c * d.z, d.y, c * d.x - s * d.z)
    }

    /// Axis-aligned world bounds (x, z) of the hospital's rooms.
    pub fn world_xz_bounds(&self, cfg: &HospitalConfig) -> (Vec2, Vec2) {
        let (lo, hi) = footprint(cfg);
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);
        for (x, z) in [(lo.x, lo.y), (hi.x, lo.y), (lo.x, hi.y), (hi.x, hi.y)] {
            let w = self.to_world(Vec3::new(x, 0.0, z));
            min = min.min(Vec2::new(w.x, w.z));
            max = max.max(Vec2::new(w.x, w.z));
        }
        (min, max)
    }
}

/// The hospital footprint in local x/z: (min, max).
pub fn footprint(cfg: &HospitalConfig) -> (Vec2, Vec2) {
    let mut lo = Vec2::splat(f32::MAX);
    let mut hi = Vec2::splat(f32::MIN);
    for r in &cfg.rooms {
        lo = lo.min(Vec2::new(r.rect[0], r.rect[1]));
        hi = hi.max(Vec2::new(r.rect[2], r.rect[3]));
    }
    (lo, hi)
}

/// Places the hospital outside one town. The town is picked from the seed; the building stands
/// `townClearanceM + townSetbackM` beyond the town's radius, turned so its street door faces the
/// town. `height` is the natural ground height.
pub fn place_near_town(
    towns: &[TownSite],
    seed: i32,
    cfg: &HospitalConfig,
    height: &dyn Fn(f32, f32) -> f32,
) -> Option<HospitalSite> {
    if towns.is_empty() {
        return None;
    }
    let mut rng = DotnetRandom::new(seed ^ 0xC0FFEE);
    let town = &towns[(rng.next_double() * towns.len() as f64) as usize % towns.len()];
    let angle = rng.next_double() as f32 * std::f32::consts::TAU;
    let dir = Vec2::new(angle.cos(), angle.sin());
    let at =
        town.center + dir * (town.radius + cfg.site.town_clearance_m + cfg.site.town_setback_m);
    let yaw = super::props::yaw_facing(dir.x, dir.y);
    // Ground height at the middle of the footprint, so the floors sit near the ground.
    let (lo, hi) = footprint(cfg);
    let mid = (lo + hi) * 0.5;
    let probe = Vec3::new(at.x, 0.0, at.y);
    let (s, c) = yaw.sin_cos();
    let local_mid = Vec3::new(mid.x, 0.0, mid.y);
    let world_mid = probe
        + Vec3::new(
            -s * local_mid.x + c * local_mid.z,
            0.0,
            -c * local_mid.x - s * local_mid.z,
        );
    let y = height(world_mid.x, world_mid.z);
    Some(HospitalSite {
        origin: Vec3::new(at.x, y, at.y),
        yaw,
        biome: town.biome,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::towns::TownSite;

    fn town() -> TownSite {
        TownSite {
            key: "test".into(),
            name: "Test".into(),
            biome: BiomeId::Plains,
            center: Vec2::new(100.0, -40.0),
            radius: 60.0,
            street_dir: Vec2::X,
            lots: Vec::new(),
        }
    }

    #[test]
    fn the_hospital_stands_outside_the_town() {
        let cfg = HospitalConfig::load().expect("data/hospital.json");
        let site = place_near_town(&[town()], 7, &cfg, &|_, _| 1.5).expect("a site");
        assert!((site.origin.y - 1.5).abs() < 1e-4);
        let d = Vec2::new(site.origin.x, site.origin.z).distance(town().center);
        assert!(
            d >= 60.0 + cfg.site.town_clearance_m,
            "the hospital is {d} m from the town"
        );
    }

    #[test]
    fn local_and_world_round_trip() {
        let cfg = HospitalConfig::load().expect("data/hospital.json");
        let site = place_near_town(&[town()], 3, &cfg, &|_, _| 0.0).expect("a site");
        for p in [
            Vec3::ZERO,
            Vec3::new(6.0, 0.0, 0.0),
            Vec3::new(-3.0, 4.0, 12.0),
        ] {
            let w = site.to_world(p);
            assert!(site.to_local(w).abs_diff_eq(p, 1e-3), "{p:?} -> {w:?}");
        }
        let (lo, hi) = site.world_xz_bounds(&cfg);
        assert!(
            hi.x > lo.x && hi.y > lo.y,
            "the hospital has a world footprint"
        );
    }
}
