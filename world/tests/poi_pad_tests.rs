//! R54-02: every normal POI cabin stands on a flat pad, so the green ground never rises through
//! its floor. Placement itself must not move (the golden fingerprint below).

use glam::{IVec2, Vec2};
use paths::repo_path;
use world::poi::{PoiGeometry, PoiInstance, PoiPlacer};
use world::poi_pad::PoiPadConfig;
use world::WorldGenerator;

const SEEDS: [i32; 2] = [42, 7];
/// Chunks checked in each direction around the spawn camp (64 m chunks).
const RANGE: i32 = 20;
/// Cabin floor top above the cabin's position.y (island_content.json cabinFloorM).
const CABIN_FLOOR_M: f32 = 0.1; // data: island_content.json cabinFloorM
/// Golden fingerprint of every POI placed in the range for seeds 42 and 7: (count, FNV-1a hash).
/// Captured from the code before the pad change. Placement must not move.
const PLACEMENT_GOLDEN: (usize, u64) = (742, 6431311053016746979);

fn world(seed: i32) -> WorldGenerator {
    WorldGenerator::from_data_dir(seed, repo_path("data")).expect("world from data")
}

fn all_pois(wgen: &WorldGenerator) -> Vec<PoiInstance> {
    let mut out = Vec::new();
    for x in -RANGE..=RANGE {
        for z in -RANGE..=RANGE {
            out.extend(PoiPlacer::place(wgen, wgen.poi_config(), IVec2::new(x, z)));
        }
    }
    out
}

fn cabins(wgen: &WorldGenerator) -> Vec<PoiInstance> {
    all_pois(wgen).into_iter().filter(|p| p.building_id == "cabin").collect()
}

/// The 4 lot corners and the centre of a POI, in world XZ.
fn footprint_points(wgen: &WorldGenerator, poi: &PoiInstance) -> [Vec2; 5] {
    let def = wgen.poi_config().get(&poi.building_id).expect("poi def");
    PoiGeometry::footprint(poi.position.x, poi.position.z, poi.yaw, def.half_width(), def.half_depth())
}

fn fnv_mix(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= *b as u64;
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

const V10_LANDMARK_IDS: [&str; 6] =
    ["poi_pileup", "poi_sawmill", "poi_dam", "poi_airstrip", "poi_prison", "poi_radio_ridge"];

fn placement_fingerprint() -> (usize, u64) {
    let mut count = 0;
    let mut hash = 0xcbf29ce484222325u64;
    for seed in SEEDS {
        let wgen = world(seed);
        // V10 D5: the six new landmark POIs are not part of the cabin placement golden
        for poi in all_pois(&wgen).into_iter().filter(|p| !V10_LANDMARK_IDS.contains(&p.id.as_str())) {
            count += 1;
            fnv_mix(&mut hash, poi.id.as_bytes());
            fnv_mix(&mut hash, poi.building_id.as_bytes());
            for v in [poi.position.x, poi.position.y, poi.position.z, poi.yaw] {
                fnv_mix(&mut hash, &v.to_bits().to_le_bytes());
            }
        }
    }
    (count, hash)
}

#[test]
fn r54_02_cabin_corners_stay_below_the_floor() {
    let mut worst = f32::MIN;
    let mut count = 0;
    for seed in SEEDS {
        let wgen = world(seed);
        for poi in cabins(&wgen) {
            count += 1;
            for p in footprint_points(&wgen, &poi) {
                let excess = wgen.height(p.x, p.y) - (poi.position.y + CABIN_FLOOR_M);
                worst = worst.max(excess);
            }
        }
    }
    assert!(count >= 40, "only {count} cabins found, need at least 40");
    assert!(
        worst <= 1e-3,
        "worst cabin corner is {worst:.3} m above the cabin floor ({count} cabins, seeds 42 and 7)"
    );
}

#[test]
fn r54_02_cabin_placement_is_unchanged() {
    assert_eq!(placement_fingerprint(), PLACEMENT_GOLDEN);
}

/// World XZ of a point given in a POI's frame (the inverse of `PoiGeometry::to_local`).
fn to_world(poi: &PoiInstance, lx: f32, lz: f32) -> (f32, f32) {
    let (c, s) = (poi.yaw.cos(), poi.yaw.sin());
    (poi.position.x + c * lx + s * lz, poi.position.z - s * lx + c * lz)
}

/// Every cabin with its world, the cabin's def and the pad config (all from data files).
fn cabin_set() -> Vec<(WorldGenerator, Vec<PoiInstance>)> {
    SEEDS.iter().map(|&seed| {
        let wgen = world(seed);
        let found = cabins(&wgen);
        (wgen, found)
    }).collect()
}

#[test]
fn r54_02_flat_zone_is_exactly_the_floor_level() {
    let cfg = PoiPadConfig::from_repo().expect("poi_pad.json");
    let mut checked = 0;
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        let (hx, hz) = (def.half_width() + cfg.flat_margin_m, def.half_depth() + cfg.flat_margin_m);
        for cabin in &found {
            for i in -6..=6 {
                for k in -6..=6 {
                    let (lx, lz) = (hx * i as f32 / 6.0, hz * k as f32 / 6.0);
                    let (x, z) = to_world(cabin, lx, lz);
                    let h = wgen.height(x, z);
                    assert!((h - cabin.position.y).abs() <= 1e-4, "flat zone height {h} != floor {}", cabin.position.y);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn r54_02_two_metres_outside_the_flat_zone_blends() {
    let cfg = PoiPadConfig::from_repo().expect("poi_pad.json");
    let mut blended = 0;
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        let hx = def.half_width() + cfg.flat_margin_m + 2.0;
        for cabin in &found {
            let (x, z) = to_world(cabin, hx, 0.0);
            let natural = wgen.height_unpadded(x, z);
            let h = wgen.height(x, z);
            let (lo, hi) = (cabin.position.y.min(natural) - 1e-4, cabin.position.y.max(natural) + 1e-4);
            assert!(h >= lo && h <= hi, "blend height {h} is outside pad {} .. ground {natural}", cabin.position.y);
            if (natural - cabin.position.y).abs() > 0.05 {
                blended += 1;
                assert!((h - natural).abs() > 1e-4, "no blend at 2 m outside the flat zone");
            }
        }
    }
    assert!(blended > 0, "no cabin had ground off its floor level to test the blend with");
}

#[test]
fn r54_02_beyond_the_blend_band_the_ground_is_natural() {
    let cfg = PoiPadConfig::from_repo().expect("poi_pad.json");
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        let far = def.half_width() + cfg.flat_margin_m + cfg.blend_m + 1.0;
        for cabin in &found {
            let (x, z) = to_world(cabin, far, 0.0);
            let (h, natural) = (wgen.height(x, z), wgen.height_unpadded(x, z));
            assert!((h - natural).abs() <= 1e-4, "{h} != natural {natural} past the blend band");
        }
    }
}

/// The placement rule bounds the height spread between the 4 lot corners (`maxSink`), so the pad
/// may move the ground at the corners by at most `maxSink`. Interior and margin cuts are not bounded
/// by placement: see the open question in tasks/R54-02-cabin-ground-pad.md Worker notes.
#[test]
fn r54_02_cut_at_the_lot_corners_stays_within_max_sink() {
    let mut worst = 0.0_f32;
    let mut max_sink = 0.0_f32;
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        let (hw, hd) = (def.half_width(), def.half_depth());
        max_sink = wgen.poi_config().max_sink;
        for cabin in &found {
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (x, z) = to_world(cabin, sx * hw, sz * hd);
                worst = worst.max((wgen.height(x, z) - wgen.height_unpadded(x, z)).abs());
            }
        }
    }
    assert!(worst <= max_sink + 1e-3, "pad moves a lot corner {worst:.3} m, max is {max_sink}");
}

#[test]
fn r54_02_non_cabin_pois_keep_their_height() {
    let mut checked = 0;
    for seed in SEEDS {
        let wgen = world(seed);
        let all = all_pois(&wgen);
        let cabin_centres: Vec<(f32, f32)> =
            all.iter().filter(|p| p.building_id == "cabin").map(|p| (p.position.x, p.position.z)).collect();
        for poi in all.iter().filter(|p| p.building_id != "cabin") {
            let far = cabin_centres
                .iter()
                .all(|(cx, cz)| (cx - poi.position.x).hypot(cz - poi.position.z) > 12.0);
            if !far {
                continue;
            }
            let (x, z) = (poi.position.x, poi.position.z);
            assert!((wgen.height(x, z) - wgen.height_unpadded(x, z)).abs() <= 1e-4, "{} moved", poi.id);
            checked += 1;
        }
    }
    assert!(checked > 0, "no non-cabin POI far from cabins to check");
}
