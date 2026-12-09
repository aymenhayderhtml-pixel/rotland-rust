//! Parked cars beside gas stations and houses (R56-03, port of CarManager.EnsurePoiCar).
//! Pure geometry and clearance rules. The rotland loader fills in `SpotSamples` from the world.

use std::f32::consts::FRAC_PI_2;

use glam::{Vec2, Vec3};

use game_core::items::Inventory;

use crate::vehicles::parts::{SalvagePlan, VehiclePartsConfig, salvage_plan as plan_salvage};
use crate::vehicles::spawn_rules;

/// Extra room kept around a parked car when checking its spot (metres).
// new: DECISIONS 2026-12-04 (R56 car footprint pad, so cars do not touch walls or trees)
pub const FOOTPRINT_PAD_M: f32 = 0.5;

/// Drop height above the ground when a car is placed (metres).
// godot: CarManager.cs:21
pub const DROP_HEIGHT_M: f32 = 1.0;

/// What the world says about one candidate spot. All answers are plain values so the rule is testable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotSamples {
    pub water_in_footprint: bool,
    pub in_poi_lot: bool,
    pub tree_in_footprint: bool,
    pub ground_spread_m: f32,
}

/// Rotates a building-local offset (lx along the building's x, lz along its z) into world XZ.
/// Same rotation as `PoiGeometry::footprint` and `spawn_rules::poi_parking_xz`.
fn local_to_world(centre: Vec2, yaw: f32, lx: f32, lz: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    Vec2::new(centre.x + lx * c + lz * s, centre.y - lx * s + lz * c)
}

/// The four parking spots around a building: east (local +x), then west, then local +z, then local -z.
/// Each sits `gap` metres outside the lot edge.
pub fn candidate_parking_spots(
    poi_xz: Vec2,
    poi_yaw: f32,
    half_width: f32,
    half_depth: f32,
    gap: f32,
) -> [Vec2; 4] {
    let ex = half_width + gap;
    let ez = half_depth + gap;
    [
        local_to_world(poi_xz, poi_yaw, ex, 0.0),
        local_to_world(poi_xz, poi_yaw, -ex, 0.0),
        local_to_world(poi_xz, poi_yaw, 0.0, ez),
        local_to_world(poi_xz, poi_yaw, 0.0, -ez),
    ]
}

/// Yaw of a car parked beside a building (faces along the wall).
pub fn parked_car_yaw(poi_yaw: f32) -> f32 {
    poi_yaw + FRAC_PI_2 // godot: CarManager.cs:23
}

/// Sample points across a padded car footprint centred on `spot`, facing `car_yaw`:
/// indices 0..4 are the corners, 4..8 the edge midpoints, 8 the centre.
pub fn footprint_samples(spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> [Vec2; 9] {
    let hw = half_width + FOOTPRINT_PAD_M;
    let hl = half_length + FOOTPRINT_PAD_M;
    let corners = [(-hw, -hl), (hw, -hl), (hw, hl), (-hw, hl)];
    let mids = [(0.0, -hl), (hw, 0.0), (0.0, hl), (-hw, 0.0)];
    let mut out = [Vec2::ZERO; 9];
    for (i, &(x, z)) in corners.iter().enumerate() {
        out[i] = local_to_world(spot, car_yaw, x, z);
    }
    for (i, &(x, z)) in mids.iter().enumerate() {
        out[4 + i] = local_to_world(spot, car_yaw, x, z);
    }
    out[8] = spot;
    out
}

/// The four padded corners of a car footprint centred on `spot` (same order as `footprint_samples`).
/// Length runs along the car's local z, which is the car's forward axis (car_solid: forward = rot * -Z).
pub fn car_footprint_corners(spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> [Vec2; 4] {
    let p = footprint_samples(spot, car_yaw, half_width, half_length);
    [p[0], p[1], p[2], p[3]]
}

/// The four corners of an axis-aligned building lot (no margin) at `centre`, turned by `yaw`.
/// Same rotation as `PoiGeometry::footprint` in world.
pub fn lot_corners(centre: Vec2, yaw: f32, half_width: f32, half_depth: f32) -> [Vec2; 4] {
    [
        local_to_world(centre, yaw, -half_width, -half_depth),
        local_to_world(centre, yaw, half_width, -half_depth),
        local_to_world(centre, yaw, half_width, half_depth),
        local_to_world(centre, yaw, -half_width, half_depth),
    ]
}

/// Separating-axis test for two convex quads given as corner lists (any winding).
/// True when they overlap or touch.
pub fn convex_overlap(a: &[Vec2], b: &[Vec2]) -> bool {
    fn project(points: &[Vec2], axis: Vec2) -> (f32, f32) {
        points
            .iter()
            .map(|p| p.dot(axis))
            .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    }
    for shape in [a, b] {
        for i in 0..shape.len() {
            let e = shape[(i + 1) % shape.len()] - shape[i];
            let axis = Vec2::new(-e.y, e.x);
            let (amin, amax) = project(a, axis);
            let (bmin, bmax) = project(b, axis);
            if amax < bmin || bmax < amin {
                return false;
            }
        }
    }
    true
}

/// True when `p` lies inside the padded car footprint centred on `spot`.
pub fn point_in_footprint(p: Vec2, spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> bool {
    let hw = half_width + FOOTPRINT_PAD_M;
    let hl = half_length + FOOTPRINT_PAD_M;
    let (s, c) = (-car_yaw).sin_cos();
    let d = p - spot;
    // Undo the car's rotation (inverse of `local_to_world`).
    let lx = d.x * c + d.y * s;
    let lz = -d.x * s + d.y * c;
    lx.abs() <= hw && lz.abs() <= hl
}

/// A spot is clear when no water, POI lot or tree is in the footprint and the ground is flat enough.
pub fn spot_is_clear(samples: &SpotSamples, max_ground_spread_m: f32) -> bool {
    !samples.water_in_footprint
        && !samples.in_poi_lot
        && !samples.tree_in_footprint
        && samples.ground_spread_m <= max_ground_spread_m
}

/// The first of `spots` (in order: east, west, +z, -z) whose samples are clear.
pub fn first_clear_spot(
    spots: &[Vec2],
    max_ground_spread_m: f32,
    check: impl Fn(Vec2) -> SpotSamples,
) -> Option<Vec2> {
    spots
        .iter()
        .copied()
        .find(|&spot| spot_is_clear(&check(spot), max_ground_spread_m))
}

/// Car drop position: spot on the ground plus the drop height.
pub fn drop_position(spot: Vec2, ground_y: f32) -> Vec3 {
    Vec3::new(spot.x, ground_y + DROP_HEIGHT_M, spot.y)
}

impl super::manager::Cars {
    /// Parks the POI's car at `spot` if the existing spawn roll wants one and none exists yet.
    /// Returns true when a car was made. Never replaces an existing record.
    pub fn ensure_poi_car(
        &mut self,
        poi_id: &str,
        building_id: &str,
        spot: Vec2,
        ground_y: f32,
        poi_yaw: f32,
        seed: i32,
    ) -> bool {
        let id = spawn_rules::poi_car_id(poi_id);
        if self.has_record(&id) || !spawn_rules::wants_car(seed, poi_id, building_id, &self.config) {
            return false;
        }
        let colour = spawn_rules::colour_for(seed, &id, &self.config);
        let fuel = spawn_rules::fuel_for(seed, &id, &self.config);
        let health = self.config.health;
        let at = drop_position(spot, ground_y);
        self.spawn_car(&id, &colour, at, parked_car_yaw(poi_yaw), fuel, health);
        true
    }

    /// True when this car is a wreck that has not been stripped for parts yet (V3).
    pub fn can_salvage(&self, car_id: &str) -> bool {
        self.get(car_id).is_some_and(|car| car.can_salvage())
    }

    /// The parts and time a salvage of `car_id` would give, or `None` when it cannot be salvaged.
    pub fn salvage_plan(&self, car_id: &str, mechanics_level: u32) -> Option<SalvagePlan> {
        if !self.can_salvage(car_id) {
            return None;
        }
        Some(plan_salvage(self.seed, car_id, mechanics_level, VehiclePartsConfig::shared()))
    }

    /// Strips a wreck after the hold finished: the parts go into `inventory` and the wreck
    /// is marked stripped. Returns what was given, or `None` when the bag has no room.
    pub fn salvage_wreck(
        &mut self,
        car_id: &str,
        inventory: &mut Inventory,
        mechanics_level: u32,
    ) -> Option<SalvagePlan> {
        let plan = self.salvage_plan(car_id, mechanics_level)?;
        if !plan.items.iter().all(|drop| inventory.can_add(&drop.item, drop.count)) {
            return None;
        }
        for drop in &plan.items {
            inventory.add(&drop.item, drop.count);
        }
        self.get_mut(car_id)?.mark_salvaged();
        Some(plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::Cars;

    #[test]
    fn a_wreck_gives_parts_once() {
        let mut cars = Cars::from_repo().expect("data/vehicles.json must load");
        cars.spawn_car("wreck_test", "red", Vec3::ZERO, 0.0, 0.0, 0.0);
        assert!(cars.can_salvage("wreck_test"));

        let plan = cars.salvage_plan("wreck_test", 0).expect("a wreck has a plan");
        assert_eq!(plan, cars.salvage_plan("wreck_test", 0).expect("the plan is stable"));

        let mut bag = Inventory::new();
        let given = cars.salvage_wreck("wreck_test", &mut bag, 0).expect("salvaged");
        assert_eq!(given, plan);
        assert!(!cars.can_salvage("wreck_test"), "a stripped wreck gives no more");
        assert!(cars.salvage_wreck("wreck_test", &mut bag, 0).is_none());
    }

    #[test]
    fn a_drivable_car_cannot_be_salvaged() {
        let mut cars = Cars::from_repo().expect("data/vehicles.json must load");
        cars.spawn_car("ok_car", "blue", Vec3::ZERO, 0.0, 20.0, 300.0);
        assert!(!cars.can_salvage("ok_car"));
        assert!(cars.salvage_plan("ok_car", 0).is_none());
    }
}
