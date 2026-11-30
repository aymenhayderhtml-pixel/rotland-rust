//! Floor outlines of the POI buildings for the ground-detail layer (R50-12): no grass tuft may
//! stand inside a building, because the floor is raised above the ground and tufts poke through it.

use glam::Vec2;
use world::{PoiBuildingDef, PoiConfigData, PoiGeometry, PoiInstance};

/// One building's floor outline: its lot (`lot` in data/poi.json), turned by the building's yaw.
#[derive(Clone)]
pub struct BuildingFootprint {
    poi: PoiInstance,
    half_w: f32,
    half_d: f32,
}

/// The outlines of the POI buildings that have a config entry. Called when the loaded chunks change,
/// never per frame.
pub fn footprints<'a>(
    pois: impl Iterator<Item = &'a PoiInstance>,
    config: &PoiConfigData,
) -> Vec<BuildingFootprint> {
    pois.filter_map(|poi| {
        let def: &PoiBuildingDef = config.get(&poi.building_id)?;
        Some(BuildingFootprint {
            poi: poi.clone(),
            half_w: def.half_width(),
            half_d: def.half_depth(),
        })
    })
    .collect()
}

/// True when the ground point `p` (world x, z) lies inside one building's floor outline.
pub fn inside_any(footprints: &[BuildingFootprint], p: Vec2) -> bool {
    footprints.iter().any(|f| {
        let (lx, lz) = PoiGeometry::to_local(&f.poi, p.x, p.y);
        lx.abs() <= f.half_w && lz.abs() <= f.half_d
    })
}

impl BuildingFootprint {
    fn same_as(&self, other: &Self) -> bool {
        self.poi.id == other.poi.id && self.poi.position == other.poi.position && self.poi.yaw == other.poi.yaw
    }

    /// A circle around the whole outline: centre and radius.
    fn circle(&self) -> (Vec2, f32) {
        let c = Vec2::new(self.poi.position.x, self.poi.position.z);
        (c, (self.half_w * self.half_w + self.half_d * self.half_d).sqrt())
    }
}

/// The outlines that came in (in `new`, not `old`) or went out (in `old`, not `new`).
pub fn changed(old: &[BuildingFootprint], new: &[BuildingFootprint]) -> Vec<BuildingFootprint> {
    let mut out: Vec<BuildingFootprint> = new.iter().filter(|n| !old.iter().any(|o| o.same_as(n))).cloned().collect();
    out.extend(old.iter().filter(|o| !new.iter().any(|n| n.same_as(o))).cloned());
    out
}

/// True when the square `min .. min + size` may touch one of the outlines (a circle around each
/// outline, so it can say yes when the answer is no, never the other way round).
pub fn near_any(outlines: &[BuildingFootprint], min: Vec2, size: f32) -> bool {
    let max = min + Vec2::splat(size);
    outlines.iter().any(|f| {
        let (c, r) = f.circle();
        c.clamp(min, max).distance_squared(c) <= r * r
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{IVec2, Vec3};
    use std::collections::HashMap;

    fn config() -> PoiConfigData {
        let cabin = PoiBuildingDef {
            id: "cabin".to_string(),
            lot: [6.0, 5.0],
            biome: HashMap::new(),
            chance_per_chunk: 1.0,
            min_flatness: 0.9,
            min_distance_from_spawn: 60.0,
            loot_table: "cabin".to_string(),
            zombies: [1, 2],
            zombie_models: Vec::new(),
            wake_height_m: 0.0,
            ignore_poi_cap: false,
        };
        PoiConfigData { buildings: vec![cabin], ..Default::default() }
    }

    /// World point of cabin-frame point (lx, lz) for a building at `centre` turned by `yaw`
    /// (the inverse of `PoiGeometry::to_local`).
    fn world_point(centre: Vec2, yaw: f32, lx: f32, lz: f32) -> Vec2 {
        let (s, c) = yaw.sin_cos();
        centre + Vec2::new(c * lx + s * lz, -s * lx + c * lz)
    }

    fn rotated_cabin() -> (PoiInstance, Vec<BuildingFootprint>) {
        let poi = PoiInstance::new("poi_t", "cabin", Vec3::new(100.0, 5.0, 200.0), 0.7);
        let fps = footprints(std::iter::once(&poi), &config());
        (poi, fps)
    }

    #[test]
    fn r50_12_rotated_building_outline_blocks_inside_and_not_outside() {
        let (poi, fps) = rotated_cabin();
        let centre = Vec2::new(poi.position.x, poi.position.z);
        assert_eq!(fps.len(), 1, "the cabin has an outline");
        // Points inside the 6 x 5 m floor, near its corners, are blocked.
        for (lx, lz) in [(2.9, 2.4), (-2.9, 2.4), (2.9, -2.4), (-2.9, -2.4), (0.0, 0.0)] {
            assert!(inside_any(&fps, world_point(centre, poi.yaw, lx, lz)), "({lx}, {lz}) is inside");
        }
        // A tuft just outside each wall stays (5 cm outside the outline).
        for (lx, lz) in [(3.05, 0.0), (-3.05, 1.0), (0.0, 2.55), (0.0, -2.55)] {
            assert!(!inside_any(&fps, world_point(centre, poi.yaw, lx, lz)), "({lx}, {lz}) is outside");
        }
    }

    #[test]
    fn r50_12_no_outline_means_nothing_is_blocked() {
        let (poi, _) = rotated_cabin();
        let centre = Vec2::new(poi.position.x, poi.position.z);
        assert!(!inside_any(&[], centre));
    }

    #[test]
    fn r50_12_buildings_without_a_config_entry_have_no_outline() {
        let poi = PoiInstance::new("city_1", "not_in_config", Vec3::new(0.0, 0.0, 0.0), 0.0);
        assert!(footprints(std::iter::once(&poi), &config()).is_empty());
    }

    /// Tufts of one cell from the real config, with and without the building check.
    fn cell_tufts(cell: IVec2, fps: &[BuildingFootprint]) -> (Vec<world::ground_detail::DetailInstance>, Vec<world::ground_detail::DetailInstance>) {
        let cfg = world::ground_detail::GroundDetailConfig::load_from_file(paths::repo_path("data/ground_detail.json"))
            .expect("ground_detail.json");
        let biome = |_p: Vec2| world::BiomeId::Plains;
        let height = |_p: Vec2| 7.5;
        let open = world::ground_detail::place(cell, &cfg, &biome, &height, &|_p: Vec2| false, 42);
        let walled = world::ground_detail::place(cell, &cfg, &biome, &height, &|p: Vec2| inside_any(fps, p), 42);
        (open, walled)
    }

    fn xz(t: &world::ground_detail::DetailInstance) -> Vec2 {
        Vec2::new(t.position.x, t.position.z)
    }

    #[test]
    fn r50_12_tufts_skip_only_the_inside_of_a_rotated_building() {
        let (poi, fps) = rotated_cabin();
        let centre = Vec2::new(poi.position.x, poi.position.z);
        let cell_m = world::ground_detail::GroundDetailConfig::load_from_file(paths::repo_path("data/ground_detail.json"))
            .expect("ground_detail.json")
            .cell_m;
        let cell = IVec2::new((centre.x / cell_m).floor() as i32, (centre.y / cell_m).floor() as i32);
        let (open, walled) = cell_tufts(cell, &fps);
        assert!(open.iter().any(|t| inside_any(&fps, xz(t))), "without the check, tufts stand inside the cabin");
        assert!(walled.iter().all(|t| !inside_any(&fps, xz(t))), "no tuft stands inside the cabin");
        // Same tufts as before everywhere else: the check only removes candidates, it draws no new random numbers.
        let expected: Vec<_> = open.iter().filter(|t| !inside_any(&fps, xz(t))).collect();
        assert_eq!(walled.len(), expected.len());
        for (a, b) in walled.iter().zip(expected) {
            assert_eq!((a.position, a.model.as_str(), a.yaw, a.scale), (b.position, b.model.as_str(), b.yaw, b.scale));
        }
    }

    #[test]
    fn r50_12_tufts_far_from_buildings_are_exactly_the_same() {
        let (poi, fps) = rotated_cabin();
        let far = IVec2::new((poi.position.x / 8.0).floor() as i32 + 60, (poi.position.z / 8.0).floor() as i32);
        let (open, walled) = cell_tufts(far, &fps);
        assert!(!open.is_empty(), "the far cell has tufts");
        assert_eq!(open.len(), walled.len());
        for (a, b) in open.iter().zip(&walled) {
            assert_eq!((a.position, a.model.as_str(), a.yaw, a.scale), (b.position, b.model.as_str(), b.yaw, b.scale));
        }
    }

    #[test]
    fn r50_12_only_buildings_that_came_or_went_count_as_changed() {
        let cfg = config();
        let a = PoiInstance::new("poi_a", "cabin", Vec3::new(0.0, 0.0, 0.0), 0.0);
        let b = PoiInstance::new("poi_b", "cabin", Vec3::new(50.0, 0.0, 0.0), 0.0);
        let only_a = footprints(std::iter::once(&a), &cfg);
        let both = footprints([&a, &b].into_iter(), &cfg);
        let came = changed(&only_a, &both);
        assert_eq!(came.len(), 1);
        assert_eq!(came[0].poi.id, "poi_b");
        let went = changed(&both, &only_a);
        assert_eq!(went.len(), 1);
        assert_eq!(went[0].poi.id, "poi_b");
        assert!(changed(&both, &both).is_empty());
    }

    #[test]
    fn r50_12_cells_near_a_changed_outline_are_made_again_and_far_ones_are_kept() {
        let (poi, fps) = rotated_cabin();
        let centre = Vec2::new(poi.position.x, poi.position.z);
        let cell_m = 8.0;
        // The cell with the centre in it, and the cell just touching the outline's edge, are near.
        assert!(near_any(&fps, Vec2::new((centre.x / cell_m).floor() * cell_m, (centre.y / cell_m).floor() * cell_m), cell_m));
        assert!(near_any(&fps, centre + Vec2::new(3.0, -1.0), cell_m));
        // Cells further than the outline's circle are kept.
        assert!(!near_any(&fps, centre + Vec2::new(6.0, 0.0), cell_m));
        assert!(!near_any(&fps, centre + Vec2::new(-40.0, 40.0), cell_m));
        assert!(!near_any(&[], centre, cell_m));
    }

    #[test]
    fn r50_12_outline_turns_with_the_building_yaw() {
        // A 6 x 5 m cabin turned a quarter turn: its long side now runs along z.
        let poi = PoiInstance::new("poi_q", "cabin", Vec3::new(0.0, 0.0, 0.0), std::f32::consts::FRAC_PI_2);
        let fps = footprints(std::iter::once(&poi), &config());
        assert!(inside_any(&fps, Vec2::new(0.0, 2.9)), "the long side now runs along z");
        assert!(!inside_any(&fps, Vec2::new(2.9, 0.0)), "the short side now runs along x");
    }
}
