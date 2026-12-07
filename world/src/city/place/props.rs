//! The phases that fill a chunk with street props, fences and road wrecks.

use glam::{IVec2, Vec2, Vec3};

use super::{
    BLOCKERS, BLOCK_SIZE, BUS_STOP_SPACING, CLUTTER, LAMP_SIDEWALK_INSET, LAMP_SPACING,
    MIN_PROP_DISTANCE, SIDEWALK_WIDTH, TOTAL_BLOCKER_WEIGHT,
    TOTAL_CLUTTER_WEIGHT, WeightedChoice,
};

use crate::city::layout::CityLayout;
use crate::generator::WorldGenerator;
use crate::random::DotnetRandom;
use crate::scatter::{PropInstance, ScatterPlacer};

fn pick_weighted(rng: &mut DotnetRandom, choices: &[WeightedChoice], total: u32) -> &'static str {
    let mut roll = rng.next(total as i32) as u32;
    for c in choices {
        if roll < c.weight {
            return c.model;
        }
        roll -= c.weight;
    }
    choices[0].model
}

pub(super) fn in_chunk(p: Vec2, coord: IVec2) -> bool {
    let cx = (p.x / BLOCK_SIZE).floor() as i32;
    let cy = (p.y / BLOCK_SIZE).floor() as i32;
    cx == coord.x && cy == coord.y
}

fn dir_yaw(d: Vec2) -> f32 {
    (-d.x).atan2(-d.y)
}

/// Walks every street segment and adds its lamps, blockers, bus stops and clutter.
pub(super) fn street_segment_props(
    generator: &WorldGenerator,
    city: &CityLayout,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    for (seg_idx, seg) in city.streets.iter().enumerate() {
        let delta = seg.b - seg.a;
        let seg_len = delta.length();
        if seg_len < 1e-4 {
            continue;
        }
        let dir = delta / seg_len;
        let perp = Vec2::new(-dir.y, dir.x);

        segment_lamps(generator, seg, seg_idx, dir, perp, coord, candidates);
        segment_blockers(generator, seg, seg_idx, dir, perp, coord, candidates);
        segment_bus_stop(generator, city, seg, dir, perp, coord, candidates);
        segment_clutter(generator, seg, seg_idx, dir, perp, coord, candidates);
    }
}

#[allow(clippy::manual_is_multiple_of)]
fn segment_lamps(
    generator: &WorldGenerator,
    seg: &crate::city::streets::StreetSegment,
    seg_idx: usize,
    dir: Vec2,
    perp: Vec2,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    // Street lamps along sidewalks
    // new: DECISIONS 2026-11-21
    let start_offset = (BLOCK_SIZE % LAMP_SPACING) * 0.5;
    let mut t = start_offset;
    let mut lamp_idx = 0;
    let seg_len = (seg.b - seg.a).length();
    while t < seg_len - 1.0 {
        let side = if (seg_idx * 3 + lamp_idx) % 2 == 0 { 1.0 } else { -1.0 };
        let offset = side * (seg.width * 0.5 - LAMP_SIDEWALK_INSET);
        let p = seg.a + dir * t + perp * offset;
        if in_chunk(p, coord) {
            // The lamp model's arm points along its back, so turn it around to hang over the street
            let facing = if side > 0.0 { perp } else { -perp };
            let yaw = dir_yaw(facing);
            let y = generator.height(p.x, p.y);
            candidates.push(PropInstance::new("street_lamp", Vec3::new(p.x, y, p.y), yaw, 1.0));
        }
        t += LAMP_SPACING;
        lamp_idx += 1;
    }
}

fn segment_blockers(
    generator: &WorldGenerator,
    seg: &crate::city::streets::StreetSegment,
    seg_idx: usize,
    dir: Vec2,
    perp: Vec2,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    // Blockers on blocked segments
    if seg.blocked {
        // new: DECISIONS 2026-11-21
        let seed = ScatterPlacer::stable_seed(generator.seed(), IVec2::new(seg_idx as i32, 6928));
        let mut rng = DotnetRandom::new(seed);
        let model_mid = pick_weighted(&mut rng, &BLOCKERS, TOTAL_BLOCKER_WEIGHT);
        // new: DECISIONS 2026-11-21
        let extra = 1 + rng.next(2);

        // Center piece
        // new: DECISIONS 2026-11-21
        let t_mid = 22.0;
        let p_mid = seg.a + dir * t_mid;
        if in_chunk(p_mid, coord) {
            let yaw = dir_yaw(perp);
            let y = generator.height(p_mid.x, p_mid.y);
            candidates.push(PropInstance::new(model_mid, Vec3::new(p_mid.x, y, p_mid.y), yaw, 1.0));
        }

        // Side 1 piece
        // new: DECISIONS 2026-11-21
        let t_s1 = 19.0;
        // new: DECISIONS 2026-11-21
        let off_s1 = -2.4;
        let model_s1 = pick_weighted(&mut rng, &BLOCKERS, TOTAL_BLOCKER_WEIGHT);
        let p_s1 = seg.a + dir * t_s1 + perp * off_s1;
        if in_chunk(p_s1, coord) {
            let yaw = dir_yaw(perp);
            let y = generator.height(p_s1.x, p_s1.y);
            candidates.push(PropInstance::new(model_s1, Vec3::new(p_s1.x, y, p_s1.y), yaw, 1.0));
        }

        // Side 2 piece (if extra == 2)
        if extra == 2 {
            // new: DECISIONS 2026-11-21
            let t_s2 = 25.0;
            // new: DECISIONS 2026-11-21
            let off_s2 = 2.4;
            let model_s2 = pick_weighted(&mut rng, &BLOCKERS, TOTAL_BLOCKER_WEIGHT);
            let p_s2 = seg.a + dir * t_s2 + perp * off_s2;
            if in_chunk(p_s2, coord) {
                let yaw = dir_yaw(perp);
                let y = generator.height(p_s2.x, p_s2.y);
                candidates.push(PropInstance::new(model_s2, Vec3::new(p_s2.x, y, p_s2.y), yaw, 1.0));
            }
        }
    }
}

fn segment_bus_stop(
    generator: &WorldGenerator,
    city: &CityLayout,
    seg: &crate::city::streets::StreetSegment,
    dir: Vec2,
    perp: Vec2,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    // Bus stop on avenues
    if seg.avenue {
        let is_horizontal = dir.x.abs() > 0.5;
        let seg_step = if is_horizontal {
            ((seg.a.x - city.origin.x) / BLOCK_SIZE).round() as i32
        } else {
            ((seg.a.y - city.origin.y) / BLOCK_SIZE).round() as i32
        };
        // Bus stop every busStopSpacing (128) m
        let segs_per_stop = (BUS_STOP_SPACING / BLOCK_SIZE).round() as i32;
        if segs_per_stop > 0 && seg_step % segs_per_stop == 0 {
            // new: DECISIONS 2026-11-21
            let t = 44.0;
            let side = if (seg_step / segs_per_stop) % 2 == 0 { 1.0 } else { -1.0 };
            let offset = side * (seg.width * 0.5 - SIDEWALK_WIDTH * 0.5);
            let p = seg.a + dir * t + perp * offset;
            if in_chunk(p, coord) {
                // The shelter model opens to its back side: turn it around so the bench faces the road
                let facing = if side > 0.0 { perp } else { -perp };
                let yaw = dir_yaw(facing);
                let y = generator.height(p.x, p.y);
                candidates.push(PropInstance::new("bus_stop", Vec3::new(p.x, y, p.y), yaw, 1.0));
            }
        }
    }
}

fn segment_clutter(
    generator: &WorldGenerator,
    seg: &crate::city::streets::StreetSegment,
    seg_idx: usize,
    dir: Vec2,
    perp: Vec2,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    // Clutter on streets/sidewalks
    // new: DECISIONS 2026-11-21
    let clutter_seed = ScatterPlacer::stable_seed(generator.seed(), IVec2::new(seg_idx as i32, 15376));
    let mut clutter_rng = DotnetRandom::new(clutter_seed);
    // data: city.json clutterPerSegment
    let count = 1 + clutter_rng.next(3);
    let mut placed_on_seg: Vec<Vec2> = Vec::new();
    for _ in 0..count {
        let model = pick_weighted(&mut clutter_rng, &CLUTTER, TOTAL_CLUTTER_WEIGHT);
        let is_wreck = model.starts_with("car_wreck");
        let mut accepted_p = None;
        // new: DECISIONS 2026-11-21
        for _ in 0..20 {
            // new: DECISIONS 2026-11-21
            let t = 12.0 + (clutter_rng.next_double() as f32) * 40.0;
            let offset = if is_wreck {
                let road_half = (seg.width * 0.5 - SIDEWALK_WIDTH).max(1.0);
                // new: DECISIONS 2026-11-21
                let usable = (road_half - 0.8).max(0.5);
                ((clutter_rng.next_double() as f32) * 2.0 - 1.0) * usable
            } else {
                let side = if clutter_rng.next(2) == 0 { 1.0 } else { -1.0 };
                side * (seg.width * 0.5 - SIDEWALK_WIDTH * 0.5)
            };
            let p = seg.a + dir * t + perp * offset;

            let mut ok = true;
            for &pos in &placed_on_seg {
                if (p - pos).length_squared() < MIN_PROP_DISTANCE * MIN_PROP_DISTANCE {
                    ok = false;
                    break;
                }
            }
            // Avoid lamp and blocker positions
            // new: DECISIONS 2026-11-21
            if ok && (t - 22.0).abs() < 3.5 && offset.abs() < 3.0 { ok = false; }
            // new: DECISIONS 2026-11-21
            if ok && (t - 8.0).abs() < 3.5 && (offset.abs() - (seg.width * 0.5 - LAMP_SIDEWALK_INSET)).abs() < 2.0 { ok = false; }
            // new: DECISIONS 2026-11-21
            if ok && (t - 32.0).abs() < 3.5 && (offset.abs() - (seg.width * 0.5 - LAMP_SIDEWALK_INSET)).abs() < 2.0 { ok = false; }
            // new: DECISIONS 2026-11-21
            if ok && (t - 56.0).abs() < 3.5 && (offset.abs() - (seg.width * 0.5 - LAMP_SIDEWALK_INSET)).abs() < 2.0 { ok = false; }
            // new: DECISIONS 2026-11-21
            if ok && seg.avenue && (t - 44.0).abs() < 3.5 && (offset.abs() - (seg.width * 0.5 - SIDEWALK_WIDTH * 0.5)).abs() < 2.0 { ok = false; }

            if ok {
                accepted_p = Some(p);
                placed_on_seg.push(p);
                break;
            }
        }
        if let Some(p) = accepted_p && in_chunk(p, coord) {
            let yaw = (clutter_rng.next_double() * std::f64::consts::TAU) as f32;
            let y = generator.height(p.x, p.y);
            candidates.push(PropInstance::new(model, Vec3::new(p.x, y, p.y), yaw, 1.0));
        }
    }
}
