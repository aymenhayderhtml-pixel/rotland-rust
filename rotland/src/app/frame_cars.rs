//! Vehicle simulation and collision ramming against zombies and wildlife.

use glam::{IVec2, Mat4, Vec2, Vec3};
use world::{LakeZone, PoiInstance, RoadKind, RoadsData, WorldGenerator};

use game::poi_cars::{self, SpotSamples};

// TODO(R11): move to game/ with tests
pub fn car_ramming(
    dt: f32,
    cars: &mut game::Cars,
    open_trunk: Option<&str>,
    car_input: &game::CarInput,
    physics: &mut physics::PhysicsWorld,
    car_solids: &mut crate::car_solid::ParkedCarSolids,
    solids_scratch: &mut Vec<(String, Mat4, bool)>,
    targets_scratch: &mut Vec<(u64, Vec3)>,
    gone_scratch: &mut Vec<glam::IVec2>,
    streamer: Option<&crate::streaming::Streamer>,
    zombies: &mut crate::zombies::Zombies,
    mut wildlife: Option<&mut crate::wildlife::Wildlife>,
    player_pos: Vec3,
    hour: f32,
    audio: &mut Option<audio::Audio>,
    mut play: Option<&mut crate::play::PlayState>,
    car_horn_cooldown: &mut f32,
    car_camera: &mut game::CarCamera,
    trunk_was_open: &mut bool,
    noise_out: &mut Vec<game::zombie::Noise>,
    noise_rings: &mut crate::app::minimap_noise::MinimapRings,
) {
    cars.is_night = !(6.0..20.0).contains(&hour);

    // The tailgate: swinging shut (trunk screen closed) gets the door thunk
    let trunk_open_now = open_trunk.is_some();
    if *trunk_was_open
        && !trunk_open_now
        && let Some(a) = audio.as_mut()
    {
        a.play_at("car_door", player_pos);
    }
    *trunk_was_open = trunk_open_now;

    if let Some(st) = streamer {
        for c in st.chunks.keys() {
            cars.respawn_chunk(*c);
        }
        gone_scratch.clear();
        gone_scratch.extend(
            cars.live_cars()
                .filter(|c| !c.is_driven())
                .map(|c| game::chunk_of(c.body.position, WorldGenerator::CHUNK_SIZE))
                .filter(|k| !st.chunks.contains_key(k)),
        );
        for &k in gone_scratch.iter() {
            cars.store_chunk(k);
        }
    }
    // The tailgate swings open for the car whose trunk screen is open
    for c in cars.live_cars_mut() {
        c.trunk_target_open = !c.is_driven() && open_trunk == Some(c.id.as_str());
    }
    let cf = cars.update(dt, car_input, physics);
    // Engine and horn noise: zombies inside the radius hear it (R50: cars were never heard before).
    // The same push the motor boat uses (boat_world::noise_push)
    crate::boat_world::noise_push::push_noise(noise_out, &cf.noise_events);
    // The same events as mini-map rings (R61-13)
    noise_rings.push_car_events(&cf.noise_events);
    let mut solid_count = 0;
    for (i, c) in cars.live_cars().enumerate() {
        solid_count += 1;
        let mat = c.draw_state().world_matrix;
        let driven = c.is_driven();
        if i < solids_scratch.len() {
            solids_scratch[i].0.clear();
            solids_scratch[i].0.push_str(&c.id);
            solids_scratch[i].1 = mat;
            solids_scratch[i].2 = driven;
        } else {
            solids_scratch.push((c.id.clone(), mat, driven));
        }
    }
    solids_scratch.truncate(solid_count);
    car_solids.sync(physics, solids_scratch);

    targets_scratch.clear();
    targets_scratch.extend(
        zombies
            .list
            .iter()
            .filter(|q| !q.health.is_dead())
            .map(|q| (q.id, q.position)),
    );
    if let Some(w) = wildlife.as_ref() {
        targets_scratch.extend(
            w.sim
                .list
                .iter()
                .filter(|a| !a.is_dead() && !a.retired)
                .map(|a| (a.id, a.position)),
        );
    }
    let mut hits_this_frame = 0usize;
    for (id, dmg, kb) in cars.run_over(targets_scratch) {
        hits_this_frame += 1;
        match wildlife.as_deref_mut() {
            Some(w) if id >= crate::wildlife::FIRST_ANIMAL_ID => {
                w.sim.hit(id, dmg, kb);
            }
            _ => {
                zombies.hit(id, dmg, kb);
            }
        }
        if let Some(a) = audio.as_mut() {
            a.play_at("car_impact", player_pos);
        }
    }
    // Impact camera shake feeding off each event
    if cf.crash {
        car_camera.add_shake(0.35 + cf.crash_intensity * 0.65);
    }
    if hits_this_frame > 0 {
        car_camera.add_shake(0.28);
    }
    if let Some(a) = audio.as_mut() {
        // A horn blips once per press, not every frame it is held
        *car_horn_cooldown = (*car_horn_cooldown - dt).max(0.0);
        if cf.horn && *car_horn_cooldown <= 0.0 {
            a.play_at("car_horn", player_pos);
            *car_horn_cooldown = 0.45;
        }
        if cf.crash {
            a.play_at("car_impact", player_pos);
        }
    }
    // Parked cars within sight of the player get a map pin (R56-06)
    if let Some(ps) = play.as_deref_mut() {
        note_parked_car_pins(cars, player_pos, &mut ps.map);
    }
    // Righted the 4x4: audio + toast + a solid camera jolt
    if cf.flip_recovered {
        car_camera.add_shake(0.40);
        if let Some(a) = audio.as_mut() {
            a.play_at("car_impact", player_pos);
        }
        if let Some(play_state) = play {
            play_state.show_toast("Righted the 4x4".into());
        }
    }
}

/// Pins every parked car (not driven) the player is within `FOUND_RADIUS` of. Pins are kept.
pub(super) fn note_parked_car_pins(cars: &game::Cars, player: Vec3, map: &mut game::MapState) {
    let player_xz = Vec2::new(player.x, player.z);
    for car in cars.live_cars().filter(|c| !c.is_driven()) {
        let car_xz = Vec2::new(car.body.position.x, car.body.position.z);
        if car_xz.distance(player_xz) <= game::MapState::FOUND_RADIUS {
            map.note_parked_car_for(&car.id, car_xz);
        }
    }
}

/// Parked cars beside gas stations and houses (R56-03). Each loaded chunk is looked at once, and only
/// once its 8 neighbours are loaded too: a lot next door can block a spot (R57-08). Until then it waits.
pub(super) fn spawn_poi_cars(
    cars: &mut game::Cars,
    streamer: &crate::streaming::Streamer,
    world_gen: &WorldGenerator,
) {
    let fresh: Vec<IVec2> = streamer
        .chunks
        .keys()
        .copied()
        .filter(|c| !cars.checked_poi_chunks.contains(c))
        .filter(|c| neighbours_loaded(*c, |n| streamer.chunks.contains_key(&n)))
        .collect();
    for coord in fresh {
        cars.checked_poi_chunks.insert(coord);
        let Some(chunk) = streamer.chunks.get(&coord) else { continue };
        for poi in &chunk.pois {
            try_poi_car(cars, streamer, world_gen, poi);
        }
    }
}

fn try_poi_car(
    cars: &mut game::Cars,
    streamer: &crate::streaming::Streamer,
    world_gen: &WorldGenerator,
    poi: &PoiInstance,
) {
    let seed = cars.seed;
    let car_id = game::poi_car_id(&poi.id);
    if cars.has_record(&car_id)
        || !cars.config.spawn_buildings.iter().any(|b| b == &poi.building_id)
        || !game::wants_car(seed, &poi.id, &poi.building_id, &cars.config)
    {
        return;
    }
    let Some(def) = world_gen.poi_config().get(&poi.building_id) else { return };
    let (hw, hl) = (cars.config.car_half_width, cars.config.car_half_length);
    let car_yaw = poi_cars::parked_car_yaw(poi.yaw);
    let xz = Vec2::new(poi.position.x, poi.position.z);
    let roads = road_widths();
    // No spot on a road (R57-08): the road's half width plus the car's half width
    let spots: Vec<Vec2> = poi_cars::candidate_parking_spots(
        xz,
        poi.yaw,
        def.half_width(),
        def.half_depth(),
        game::PARKING_GAP,
    )
    .into_iter()
    .filter(|s| {
        roads.is_none_or(|r| !spot_on_road(world_gen.roads().distance_to_road(*s), r, hw))
    })
    .collect();
    // Every loaded building's exact lot rectangle (no margin), including this one.
    let lots: Vec<[Vec2; 4]> = streamer
        .chunks
        .values()
        .flat_map(|c| c.pois.iter())
        .filter_map(|p| {
            let d = world_gen.poi_config().get(&p.building_id)?;
            let centre = Vec2::new(p.position.x, p.position.z);
            Some(poi_cars::lot_corners(centre, p.yaw, d.half_width(), d.half_depth()))
        })
        .collect();
    let spread = cars.config.max_ground_spread_m;
    let spot = poi_cars::first_clear_spot(&spots, spread, |s| {
        spot_samples(streamer, world_gen, &lots, s, car_yaw, hw, hl)
    });
    if let Some(spot) = spot {
        let ground = world_gen.height(spot.x, spot.y);
        cars.ensure_poi_car(&poi.id, &poi.building_id, spot, ground, poi.yaw, seed);
    }
}

/// True when the 8 chunks around `coord` are all loaded (R57-08).
pub(super) fn neighbours_loaded(coord: IVec2, is_loaded: impl Fn(IVec2) -> bool) -> bool {
    (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| IVec2::new(dx, dz)))
        .filter(|d| *d != IVec2::ZERO)
        .all(|d| is_loaded(coord + d))
}

/// True when a car centre is closer to a road than the road's half width plus the car's (R57-08).
/// `nearest` is the road query result: the distance and kind of the closest road.
pub(super) fn spot_on_road(nearest: Option<(f32, RoadKind)>, roads: &RoadsData, car_half_width: f32) -> bool {
    nearest.is_some_and(|(dist, kind)| dist < kind.width(roads) * 0.5 + car_half_width)
}

/// The road widths from data/roads.json, read once. None if the file is missing (no road check).
fn road_widths() -> Option<&'static RoadsData> {
    static ROADS: std::sync::OnceLock<Option<RoadsData>> = std::sync::OnceLock::new();
    ROADS.get_or_init(|| RoadsData::load().ok()).as_ref()
}

/// Reads the world under one candidate car footprint.
fn spot_samples(
    streamer: &crate::streaming::Streamer,
    world_gen: &WorldGenerator,
    lots: &[[Vec2; 4]],
    spot: Vec2,
    car_yaw: f32,
    hw: f32,
    hl: f32,
) -> SpotSamples {
    let pts = poi_cars::footprint_samples(spot, car_yaw, hw, hl);
    let water = pts.iter().any(|p| is_water(world_gen, *p));
    let car = poi_cars::car_footprint_corners(spot, car_yaw, hw, hl);
    let in_lot = lots.iter().any(|lot| poi_cars::convex_overlap(&car, lot));
    let tree = streamer.chunks.iter().any(|(coord, c)| {
        c.trees.iter().any(|t| {
            !streamer.felled.contains(&(*coord, t.index))
                && poi_cars::point_in_footprint(
                    Vec2::new(t.position.x, t.position.z),
                    spot,
                    car_yaw,
                    hw,
                    hl,
                )
        })
    });
    let corners = &pts[..4];
    let heights: Vec<f32> = corners.iter().map(|p| world_gen.height(p.x, p.y)).collect();
    let max = heights.iter().copied().fold(f32::MIN, f32::max);
    let min = heights.iter().copied().fold(f32::MAX, f32::min);
    SpotSamples {
        water_in_footprint: water,
        in_poi_lot: in_lot,
        tree_in_footprint: tree,
        ground_spread_m: max - min,
    }
}

fn is_water(world_gen: &WorldGenerator, p: Vec2) -> bool {
    if world_gen.rivers().water_at(p.x, p.y).is_some() {
        return true;
    }
    world_gen.lake().is_some_and(|lake| {
        lake.contains_region(p) && matches!(lake.zone_at(p), LakeZone::Shallow | LakeZone::Deep)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roads() -> RoadsData {
        RoadsData::from_json(
            r#"{"trailhead_margin":30.0,"trail_width":4.0,"highway_width":8.0,"point_spacing":20.0,
            "wiggle_m":40.0,"wiggle_frequency":0.0012,"ring_radius_from_towns":1.0}"#,
        )
        .expect("roads json parses")
    }

    #[test]
    fn loop_fix_spot_on_highway_is_rejected() {
        let r = roads();
        // Highway half width 4 m + car half width 0.8 m = 4.8 m
        assert!(spot_on_road(Some((4.7, RoadKind::Highway)), &r, 0.8));
        assert!(!spot_on_road(Some((4.9, RoadKind::Highway)), &r, 0.8));
        assert!(!spot_on_road(None, &r, 0.8), "no road near: the spot is fine");
    }

    #[test]
    fn loop_fix_spot_on_trail_uses_the_trail_width() {
        let r = roads();
        // Trail half width 2 m + car half width 0.8 m = 2.8 m
        assert!(spot_on_road(Some((2.7, RoadKind::Trail)), &r, 0.8));
        assert!(!spot_on_road(Some((3.0, RoadKind::Trail)), &r, 0.8));
    }

    #[test]
    fn loop_fix_poi_car_waits_for_all_eight_neighbours() {
        let origin = IVec2::new(4, -2);
        assert!(neighbours_loaded(origin, |_| true));
        assert!(!neighbours_loaded(origin, |n| n != IVec2::new(5, -3)), "one corner missing");
        assert!(!neighbours_loaded(origin, |n| n != IVec2::new(4, -1)), "one side missing");
        assert!(!neighbours_loaded(origin, |_| false));
    }
}
