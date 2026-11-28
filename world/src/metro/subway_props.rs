//! Subway station props for one 64 m chunk (R46a). Pure: no GPU, no physics.
//!
//! Models are visual only (colliders come from `subway_walk.rs`). Positions come from the station
//! frame in `subway.rs`: x along the platform, y toward the kiosk side, yaw 0 or a half turn.
//! Model yaw: the kiosk and stair front (+Y in Blender, -Z in the game) faces the street, so the
//! kiosk model yaw is `PI - station yaw`; the train and room pieces use the station yaw.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::metro::subway::{SubwayStation, platform_track_z, station_at, subway_stations};
use crate::scatter::PropInstance;

const KIOSK: &str = "subway_kiosk_entrance";
const STAIR: &str = "subway_stair_flight";
const TRAIN: &str = "subway_train_car";
const SLAB: &str = "subway_platform_slab";
const TRACK: &str = "subway_track_bed";
const WALL: &str = "subway_wall_tile_panel";
const TURNSTILE: &str = "subway_turnstile";
const BOOTH: &str = "subway_ticket_booth";
const BENCH: &str = "subway_bench_row";
const LITTER: &str = "subway_litter_pile";
// new: DECISIONS 2026-11-28 (R46a tile sizes from the model bounds: slab 4 x 2, wall 2 m, bench 2.4 m)
const SLAB_X: f32 = 4.0;
const SLAB_Z: f32 = 2.0;
const WALL_W: f32 = 2.0;
// new: DECISIONS 2026-11-28 (no hall wall within 2.5 m of the platform stair, half of its 3 m width plus a gap)
const STAIR_GAP_HALF_M: f32 = 2.5;
// new: DECISIONS 2026-11-28 (stair flight top step sits this far from the kiosk centre, see models task 02)
const STAIR_TOP_M: f32 = 2.25;
// new: DECISIONS 2026-11-28 (train origin is its wheel bottoms; the car floor is 0.4 m above them)
const TRAIN_FLOOR_M: f32 = 0.4;
// new: DECISIONS 2026-11-28 (track bed top sits just under the wheel bottoms)
const TRACK_DROP_M: f32 = 0.7;
// new: DECISIONS 2026-11-28 (hall pieces: turnstile row, booth, benches, litter; station frame metres)
const TURNSTILE_Y_M: f32 = 13.0; // new: DECISIONS 2026-11-28 (turnstile row, hall frame y)
const TURNSTILE_XS: [f32; 3] = [-3.0, 0.0, 3.0]; // new: DECISIONS 2026-11-28 (three turnstiles)
const BOOTH_AT: [f32; 2] = [-7.0, 14.5]; // new: DECISIONS 2026-11-28 (ticket booth)
const BENCH_AT: [[f32; 2]; 2] = [[-6.0, 21.0], [6.0, 21.0]]; // new: DECISIONS 2026-11-28 (two bench rows)
const LITTER_AT: [[f32; 2]; 2] = [[-4.0, 22.0], [5.0, 12.0]]; // new: DECISIONS 2026-11-28 (two litter piles)

/// Every prop of every station that touches chunk `coord` (by its origin point).
pub fn subway_props_in_chunk(stations: &[SubwayStation], coord: IVec2) -> Vec<PropInstance> {
    let mut out = Vec::new();
    for st in stations {
        for (model, pos, yaw) in station_pieces(st) {
            if chunk_of(pos) == coord {
                out.push(PropInstance::new(model, pos, yaw, 1.0));
            }
        }
    }
    out
}

/// True when a surface prop stands on a station footprint (kiosk, shaft or the station above).
pub fn on_station(stations: &[SubwayStation], p: Vec3) -> bool {
    station_at(stations, Vec2::new(p.x, p.z)).is_some()
}

impl WorldGenerator {
    /// The station list for this world (empty when the city has no metro).
    pub fn subway_stations(&self) -> Vec<SubwayStation> {
        self.metro_world().map(|m| subway_stations(&m.layout)).unwrap_or_default()
    }

    /// The terrain cut mask for one chunk (see `subway_cut::cut_cells`).
    pub fn chunk_subway_holes(&self, coord: IVec2) -> Option<Vec<bool>> {
        crate::metro::subway_cut::cut_cells(&self.subway_stations(), coord)
    }
}

fn chunk_of(p: Vec3) -> IVec2 {
    IVec2::new(
        (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (p.z / WorldGenerator::CHUNK_SIZE).floor() as i32,
    )
}

/// All pieces of one station as (model, world position, model yaw).
fn station_pieces(st: &SubwayStation) -> Vec<(&'static str, Vec3, f32)> {
    let data = &st.layout;
    let (g, h, p) = (st.ground_y, st.hall_floor_y, st.platform_floor_y);
    let kiosk_yaw = PI - st.yaw;
    let room_yaw = st.yaw;
    let mut out = Vec::new();
    let at = |local: Vec2, y: f32| {
        let w = st.to_world(local);
        Vec3::new(w.x, y, w.y)
    };

    // Street entrances: kiosk on the street, stair flight down the middle of it.
    let kiosk_local = data.plan.kiosk_centres_m.map(Vec2::from);
    for &k in &kiosk_local {
        out.push((KIOSK, at(k, g), kiosk_yaw));
        out.push((STAIR, at(k + Vec2::new(0.0, STAIR_TOP_M), g), kiosk_yaw));
    }

    // Ticket hall: floor and walls, turnstiles, booth, benches, litter.
    let hall = Vec2::from(data.plan.hall_centre_m);
    let (hs, ps) = (Vec2::from(data.sizes.hall_m), Vec2::from(data.sizes.platform_m));
    grid(hall, hs, Vec2::new(SLAB_X, SLAB_Z), |c| out.push((SLAB, at(c, h), room_yaw)));
    let (x0, x1) = (hall.x - hs.x * 0.5, hall.x + hs.x * 0.5);
    let (y0, y1) = (hall.y - hs.y * 0.5, hall.y + hs.y * 0.5);
    for n in 0..(hs.x / WALL_W) as i32 {
        let x = x0 + WALL_W * (n as f32 + 0.5);
        // The platform stair leaves the hall on its near side: no wall there.
        if (x - hall.x).abs() > STAIR_GAP_HALF_M {
            out.push((WALL, at(Vec2::new(x, y0), h), room_yaw));
        }
        out.push((WALL, at(Vec2::new(x, y1), h), room_yaw));
    }
    for n in 0..(hs.y / WALL_W) as i32 {
        let y = y0 + WALL_W * (n as f32 + 0.5);
        for x in [x0, x1] {
            out.push((WALL, at(Vec2::new(x, y), h), room_yaw + FRAC_PI_2));
        }
    }
    for x in TURNSTILE_XS {
        out.push((TURNSTILE, at(Vec2::new(x, TURNSTILE_Y_M), h), room_yaw));
    }
    out.push((BOOTH, at(Vec2::from(BOOTH_AT), h), room_yaw));
    for b in BENCH_AT {
        out.push((BENCH, at(Vec2::from(b), h), room_yaw));
    }
    for l in LITTER_AT {
        out.push((LITTER, at(Vec2::from(l), h), room_yaw));
    }

    // Platform: slabs, track bed, end walls, and one train car per car centre.
    grid(Vec2::from(data.plan.platform_centre_m), ps, Vec2::new(SLAB_X, SLAB_Z), |c| {
        out.push((SLAB, at(c, p), room_yaw))
    });
    let track_z = platform_track_z(data);
    grid(Vec2::new(0.0, track_z), Vec2::new(ps.x, 0.0), Vec2::new(SLAB_X, 0.0), |c| {
        out.push((TRACK, at(c, p - TRACK_DROP_M), room_yaw))
    });
    let (px0, px1) = (-ps.x * 0.5, ps.x * 0.5);
    let py0 = -ps.y * 0.5;
    for n in 0..(ps.y / WALL_W) as i32 {
        let y = py0 + WALL_W * (n as f32 + 0.5);
        for x in [px0, px1] {
            out.push((WALL, at(Vec2::new(x, y), p), room_yaw + FRAC_PI_2));
        }
    }
    for &c in &st.train_car_centres {
        out.push((TRAIN, Vec3::new(c.x, p - TRAIN_FLOOR_M, c.y), room_yaw));
    }
    out
}

/// Calls `f` with the centre of every tile of a `size` rectangle centred on `centre`, tiles `step` wide.
fn grid(centre: Vec2, size: Vec2, step: Vec2, mut f: impl FnMut(Vec2)) {
    let cols = (size.x / step.x).round() as i32;
    let rows = if step.y > 0.0 { (size.y / step.y).round() as i32 } else { 1 };
    for i in 0..cols {
        for j in 0..rows {
            let x = centre.x - size.x * 0.5 + step.x * (i as f32 + 0.5);
            let y = if step.y > 0.0 {
                centre.y - size.y * 0.5 + step.y * (j as f32 + 0.5)
            } else {
                centre.y
            };
            f(Vec2::new(x, y));
        }
    }
}
