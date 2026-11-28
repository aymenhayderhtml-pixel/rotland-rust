//! The inner street strips of the wild park (R45-02 follow-up). The city's two inner street
//! lines through the park (park-local x or z = -32 and +32) are taken back by nature: plants at
//! half the park's density, tufts through the cracks, fallen leaves and a few abandoned wrecks.
//! A clear walking lane stays down the middle of each strip. Outer boundary streets get none.
//! The road layout itself is not changed. Pure logic, no GPU.

use std::f32::consts::TAU;

use glam::Vec2;

use crate::metro::loot_helpers::mix_seed;
use crate::metro::park::{ParkLayout, ParkSite, park_world_to_local};
use crate::metro::park_scatter::{ATTEMPTS_PER_ITEM, Blockers, ScatterItem, dir_yaw};
use crate::metro::state::MetroWorld;
use crate::random::DotnetRandom;

const STRIP_SALT: &[u8] = b"park_strips";
/// A street line closer than this to the park edge is an outer boundary line (metres).
const BOUNDARY_NEAR_M: f32 = 1.0; // new: DECISIONS 2026-11-28
/// Float slack when testing whether a street is straight along x or z.
const SEG_EPS: f32 = 1e-3; // new: DECISIONS 2026-11-28
/// Wrecks stay off the ends of a strip (the junctions), as a fraction of its length.
const CAR_T_MIN: f32 = 0.15; // new: DECISIONS 2026-11-28
const CAR_T_SPAN: f32 = 0.7; // new: DECISIONS 2026-11-28

/// One inner street segment in park-local metres (a straight run of street centreline).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Strip {
    pub a: Vec2,
    pub b: Vec2,
    pub width: f32,
}

impl Strip {
    fn dir(&self) -> Vec2 {
        (self.b - self.a).normalize_or(Vec2::X)
    }

    fn perp(&self) -> Vec2 {
        let d = self.dir();
        Vec2::new(-d.y, d.x)
    }

    fn vertical(&self) -> bool {
        (self.a.x - self.b.x).abs() < SEG_EPS
    }

    /// Which straight line the segment lies on: (runs along z?, rounded coordinate).
    fn line_key(&self) -> (bool, i32) {
        let coord = if self.vertical() { self.a.x } else { self.a.y };
        (self.vertical(), (coord * 10.0).round() as i32)
    }
}

/// The inner street segments that run through the park (not the outer boundary lines).
pub(super) fn inner_strips(metro: &MetroWorld, site: &ParkSite) -> Vec<Strip> {
    let mut out = Vec::new();
    for s in &metro.layout.streets {
        let a = park_world_to_local(site, metro.layout.site.to_world(s.a));
        let b = park_world_to_local(site, metro.layout.site.to_world(s.b));
        let strip = Strip { a, b, width: s.width };
        if !(strip.vertical() || (a.y - b.y).abs() < SEG_EPS) {
            continue;
        }
        let (coord, half) = if strip.vertical() { (a.x, site.half.x) } else { (a.y, site.half.y) };
        let mid = (a + b) * 0.5;
        let on_park = mid.x.abs() <= site.half.x && mid.y.abs() <= site.half.y;
        if on_park && coord.abs() < half - BOUNDARY_NEAR_M {
            out.push(strip);
        }
    }
    out
}

/// Every inner street strip item, drawn from its own seed (deterministic).
pub(super) fn park_strip_items(metro: &MetroWorld, site: &ParkSite, layout: &ParkLayout) -> Vec<ScatterItem> {
    let strips = inner_strips(metro, site);
    if strips.is_empty() {
        return Vec::new();
    }
    let mut rng = DotnetRandom::new(mix_seed(&metro.layout.site, 0, 0, STRIP_SALT));
    let blockers = Blockers::new(metro, site, layout);
    let lane = layout.inner_street_lane_m * 0.5;
    // Plants at the park's density times `innerStreetDensityShare`, over the strips' area.
    let strip_area: f32 = strips.iter().map(|s| (s.b - s.a).length() * s.width).sum();
    let park_area = site.half.x * site.half.y * 4.0;
    let share = layout.inner_street_density_share * strip_area / park_area;
    let tree_target = (share * layout.tree_count as f32).round() as usize;
    let bush_target = (share * layout.bush_count as f32).round() as usize;

    let mut out = Vec::new();
    place_on_strips(&mut rng, &blockers, &strips, &layout.tree_models, tree_target, lane, &mut out);
    place_on_strips(&mut rng, &blockers, &strips, &layout.bush_models, bush_target, lane, &mut out);
    place_on_strips(
        &mut rng,
        &blockers,
        &strips,
        &layout.inner_street_tuft_models,
        layout.inner_street_tuft_count,
        lane,
        &mut out,
    );
    place_on_strips(
        &mut rng,
        &blockers,
        &strips,
        std::slice::from_ref(&layout.inner_street_leaf_model),
        layout.inner_street_leaf_count,
        lane,
        &mut out,
    );
    place_cars(&mut rng, &blockers, &strips, layout, &mut out);
    out
}

/// Scatters `count` items of random `models` across the strips, never inside the walking lane
/// (`lane` is the half width of the clear lane).
fn place_on_strips(
    rng: &mut DotnetRandom,
    b: &Blockers,
    strips: &[Strip],
    models: &[String],
    count: usize,
    lane: f32,
    out: &mut Vec<ScatterItem>,
) {
    if models.is_empty() || count == 0 {
        return;
    }
    let mut placed = 0;
    for _ in 0..count * ATTEMPTS_PER_ITEM {
        if placed >= count {
            break;
        }
        let s = &strips[rng.next(strips.len() as i32) as usize];
        let t = rng.next_double() as f32;
        let offset = (rng.next_double() as f32 * 2.0 - 1.0) * s.width * 0.5;
        if offset.abs() < lane {
            continue;
        }
        let local = s.a + (s.b - s.a) * t + s.perp() * offset;
        if !b.plant_ok(local) || in_any_lane(strips, local, lane) {
            continue;
        }
        let model = &models[rng.next(models.len() as i32) as usize];
        let yaw = rng.next_double() as f32 * TAU;
        out.push(ScatterItem { model: model.clone(), local, yaw });
        placed += 1;
    }
}

/// True when `p` lies in the walking lane of any strip (a crossing keeps both lanes clear).
fn in_any_lane(strips: &[Strip], p: Vec2, lane: f32) -> bool {
    strips.iter().any(|s| {
        let d = p - s.a;
        let along = d.dot(s.dir());
        let across = d.dot(s.perp());
        (0.0..=(s.b - s.a).length()).contains(&along) && across.abs() < lane
    })
}

/// Abandoned wrecks: per inner line, `innerStreetCarsPerStrip` [min, max] of them, parked
/// along the strip, beside the lane, facing down the strip.
fn place_cars(rng: &mut DotnetRandom, b: &Blockers, strips: &[Strip], layout: &ParkLayout, out: &mut Vec<ScatterItem>) {
    let [lo, hi] = layout.inner_street_cars_per_strip;
    if layout.inner_street_car_models.is_empty() || hi == 0 || lo > hi {
        return;
    }
    let lane = layout.inner_street_lane_m * 0.5;
    let car_half = layout.inner_street_car_half_m;
    let mut keys: Vec<(bool, i32)> = Vec::new();
    for s in strips {
        if !keys.contains(&s.line_key()) {
            keys.push(s.line_key());
        }
    }
    for key in keys {
        let members: Vec<&Strip> = strips.iter().filter(|s| s.line_key() == key).collect();
        let cars = lo + rng.next((hi - lo + 1) as i32) as usize;
        for _ in 0..cars {
            let s = members[rng.next(members.len() as i32) as usize];
            let t = CAR_T_MIN + CAR_T_SPAN * rng.next_double() as f32;
            let side = if rng.next_double() < 0.5 { -1.0 } else { 1.0 };
            let near = lane + car_half;
            let far = s.width * 0.5 - car_half;
            let frac = rng.next_double() as f32;
            if far <= near {
                continue;
            }
            let offset = side * (near + frac * (far - near));
            let local = s.a + (s.b - s.a) * t + s.perp() * offset;
            if !b.plant_ok(local) || in_any_lane(strips, local, lane) {
                continue;
            }
            let model = &layout.inner_street_car_models[rng.next(layout.inner_street_car_models.len() as i32) as usize];
            out.push(ScatterItem { model: model.clone(), local, yaw: dir_yaw(s.dir()) });
        }
    }
}
