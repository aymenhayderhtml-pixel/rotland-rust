//! Subway station props for one 64 m chunk (R46a). Pure: no GPU, no physics.
//!
//! Models are visual only (colliders come from `subway_walk.rs`, and the wall panels' from
//! `subway_wall_solids.rs`). Positions come from the station
//! frame in `subway.rs`: x along the platform, y toward the kiosk side, yaw 0 or a half turn.
//! Model yaw: the kiosk and stair front (+Y in Blender, -Z in the game) faces the street, so the
//! kiosk model yaw is `PI - station yaw`; the train and room pieces use the station yaw.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::metro::subway::{SubwayStation, platform_track_z, station_at, subway_stations};
use crate::metro::subway_walk::pillar_centres;
use crate::metro::tunnel::default_tunnels;
use crate::metro::tunnel_path::open_ends_for;
use crate::scatter::PropInstance;

const KIOSK: &str = "subway_kiosk_entrance";
const STAIR: &str = "subway_stair_flight";
const TRAIN: &str = "subway_train_car";
const SLAB: &str = "subway_platform_slab";
const TRACK: &str = "subway_track_bed";
pub(crate) const WALL: &str = "subway_wall_tile_panel";
pub(crate) const SEGMENT: &str = "subway_wall_segment";
const CEILING: &str = "subway_ceiling_segment";
const PILLAR: &str = "subway_pillar";
const TURNSTILE: &str = "subway_turnstile";
const BOOTH: &str = "subway_ticket_booth";
const BENCH: &str = "subway_bench_row";
const LITTER: &str = "subway_litter_pile";
// new: DECISIONS 2026-11-28 (R46a tile sizes from the model bounds: slab 4 x 2, bench 2.4 m)
const SLAB_X: f32 = 4.0;
const SLAB_Z: f32 = 2.0;
// new: DECISIONS 2026-11-28 (R46a-07 shell: ceiling slab 4 x 2 m, wall segment 2 m, model sizes)
const CEIL_W_M: f32 = 4.0;
const CEIL_D_M: f32 = 2.0;
pub(crate) const SEG_M: f32 = 2.0;
// new: DECISIONS 2026-11-28 (R46a-07 shell: tile panel 0.2 m in front of its wall segment)
const PANEL_OFFSET_M: f32 = 0.2;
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
const BENCH_AT: [[f32; 2]; 2] = [[-4.0, 22.5], [4.0, 22.5]]; // new: DECISIONS 2026-11-29 (R48: between the shaft walls, not in them)
const LITTER_AT: [[f32; 2]; 2] = [[-4.0, 22.0], [5.0, 12.0]]; // new: DECISIONS 2026-11-28 (two litter piles)

/// Every prop of every station that touches chunk `coord` (by its origin point).
pub fn subway_props_in_chunk(stations: &[SubwayStation], coord: IVec2) -> Vec<PropInstance> {
    let mut out = Vec::new();
    for st in stations {
        let open = open_ends_for(st, stations);
        for (model, pos, yaw) in station_pieces(st, open) {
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
    /// Ground cells cut in one chunk: subway shafts plus the mineral mine's mouth (MINE-2A).
    pub fn chunk_subway_holes(&self, coord: IVec2) -> Option<Vec<bool>> {
        let shafts = crate::metro::subway_cut::cut_cells(&self.subway_stations(), coord);
        crate::mine::merge_cut_masks(shafts, self.mine_cut_cells(coord))
    }
}

fn chunk_of(p: Vec3) -> IVec2 {
    IVec2::new(
        (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (p.z / WorldGenerator::CHUNK_SIZE).floor() as i32,
    )
}

/// All pieces of one station as (model, world position, model yaw). `open` marks the platform ends
/// that open into a tunnel (no end wall there).
pub(crate) fn station_pieces(st: &SubwayStation, open: [bool; 2]) -> Vec<(&'static str, Vec3, f32)> {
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

    // Platform stair: the flight from the hall's stair edge down to the platform (same model and yaw
    // rule as the kiosk stairs: it runs toward the platform). R46a-07: fills the stair gap visually.
    let stair_top = hall.y - hs.y * 0.5;
    out.push((STAIR, at(Vec2::new(0.0, stair_top), h), kiosk_yaw));

    // Platform: slabs, track bed, end walls, and one train car per car centre.
    grid(Vec2::from(data.plan.platform_centre_m), ps, Vec2::new(SLAB_X, SLAB_Z), |c| {
        out.push((SLAB, at(c, p), room_yaw))
    });
    let track_z = platform_track_z(data);
    grid(Vec2::new(0.0, track_z), Vec2::new(ps.x, 0.0), Vec2::new(SLAB_X, 0.0), |c| {
        out.push((TRACK, at(c, p - TRACK_DROP_M), room_yaw))
    });
    // R46a-07 pass 2: the track-side floor beyond the train ends had no visual floor (the view fell
    // through to a pale surface below). Slabs fill it: one per end, centred between train and end wall.
    let train_half = data.sizes.car_length_m * data.sizes.train_cars as f32 * 0.5;
    let end_x = (train_half + ps.x * 0.5) * 0.5;
    for x in [-end_x, end_x] {
        out.push((SLAB, at(Vec2::new(x, track_z + data.sizes.car_width_m * 0.5), p), room_yaw));
    }
    // R46b: the car model has its door on model +Z, the collider gap is on the platform side; turned
    // half a turn so the door faces the platform (it faced the track).
    for &c in &st.train_car_centres {
        out.push((TRAIN, Vec3::new(c.x, p - TRAIN_FLOOR_M, c.y), room_yaw + std::f32::consts::PI));
    }
    shell_pieces(st, open, &mut out);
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

/// Visual shell of one station (R46a-07): ceiling slabs, wall segments with tile panels, shaft walls
/// and pillars. The holes match the collision boxes in `subway_walk.rs` (stair gap, shaft openings).
fn shell_pieces(st: &SubwayStation, open: [bool; 2], out: &mut Vec<(&'static str, Vec3, f32)>) {
    let data = &st.layout;
    let (h, p) = (st.hall_floor_y, st.platform_floor_y);
    let hall_top = h + data.depths.hall_height_m;
    let plat_top = p + data.depths.platform_height_m;
    let (hall, hs) = (Vec2::from(data.plan.hall_centre_m), Vec2::from(data.sizes.hall_m));
    let (plat, ps) = (Vec2::from(data.plan.platform_centre_m), Vec2::from(data.sizes.platform_m));
    let room_yaw = st.yaw;
    let at = |local: Vec2, y: f32| {
        let w = st.to_world(local);
        Vec3::new(w.x, y, w.y)
    };

    // Shaft openings: x ranges of each kiosk, from the kiosk's near edge to the hall's far wall.
    let kiosk_half = Vec2::from(data.sizes.kiosk_m) * 0.5;
    let shafts: Vec<(f32, f32)> = data
        .plan
        .kiosk_centres_m
        .iter()
        .map(|c| (c[0] - kiosk_half.x, c[0] + kiosk_half.x))
        .collect();
    let shaft_z0 = data.plan.kiosk_centres_m.iter().map(|c| c[1] - kiosk_half.y).fold(f32::MAX, f32::min);
    let (hx0, hz0) = (hall.x - hs.x * 0.5, hall.y - hs.y * 0.5);
    let (hz1, hx1) = (hall.y + hs.y * 0.5, hall.x + hs.x * 0.5);
    let in_shaft = |c: Vec2| c.y >= shaft_z0 && shafts.iter().any(|&(a, b)| c.x >= a && c.x <= b);

    // Hall ceiling: 4 x 2 m slabs on the hall grid (the column edges match the shaft openings).
    for i in 0..=(hs.x / CEIL_W_M).round() as i32 {
        for j in 0..(hs.y / CEIL_D_M).round() as i32 {
            let c = Vec2::new(hx0 + CEIL_W_M * i as f32, hz0 + CEIL_D_M * (j as f32 + 0.5));
            if !in_shaft(c) {
                out.push((CEILING, at(c, hall_top), room_yaw));
            }
        }
    }
    // The strip between the platform and the hall (over the earth block, the stair passes through it)
    // gets the hall ceiling height, so the street pavement is not seen from below through the stair.
    let strip_z0 = plat.y + ps.y * 0.5;
    let strip_len = hz0 - strip_z0;
    grid(Vec2::new(plat.x, strip_z0 + strip_len * 0.5), Vec2::new(ps.x, strip_len), Vec2::new(CEIL_W_M, CEIL_D_M), |c| {
        out.push((CEILING, at(c, hall_top), room_yaw))
    });
    // Platform ceiling: whole platform incl. the train side, rows rounded up to the 2 m grid.
    let (track_z, plat_z1) = (platform_track_z(data), plat.y + ps.y * 0.5);
    let track_mid = track_z + data.sizes.car_width_m * 0.5;
    let rows_len = ((plat_z1 - track_z) / CEIL_D_M).ceil() * CEIL_D_M;
    grid(Vec2::new(plat.x, track_z + rows_len * 0.5), Vec2::new(ps.x, rows_len), Vec2::new(CEIL_W_M, CEIL_D_M), |c| {
        out.push((CEILING, at(c, plat_top), room_yaw))
    });

    // Hall walls: the stair side (gap at the stair), the far sides, the kiosk side (shaft gaps).
    let stair_gap = |c: Vec2| (c.x - hall.x).abs() < STAIR_GAP_HALF_M;
    wall_run(out, st, Vec2::new(hx0, hz0), Vec2::new(hx1, hz0), h, Vec2::Y, &stair_gap);
    wall_run(out, st, Vec2::new(hx0, hz1), Vec2::new(hx1, hz1), h, -Vec2::Y, &in_shaft);
    wall_run(out, st, Vec2::new(hx0, hz0), Vec2::new(hx0, hz1), h, Vec2::X, &|_| false);
    wall_run(out, st, Vec2::new(hx1, hz0), Vec2::new(hx1, hz1), h, -Vec2::X, &|_| false);
    // Shaft walls: both sides of each opening, from the hall floor up to the street.
    for &(a, b) in &shafts {
        wall_run(out, st, Vec2::new(a, shaft_z0), Vec2::new(a, hz1), h, Vec2::X, &|_| false);
        wall_run(out, st, Vec2::new(b, shaft_z0), Vec2::new(b, hz1), h, -Vec2::X, &|_| false);
    }

    // Platform walls: back side (stair gap), track side (behind the train), both ends.
    let (px0, px1) = (plat.x - ps.x * 0.5, plat.x + ps.x * 0.5);
    wall_run(out, st, Vec2::new(px0, plat_z1), Vec2::new(px1, plat_z1), p, -Vec2::Y, &stair_gap);
    wall_run(out, st, Vec2::new(px0, track_z), Vec2::new(px1, track_z), p, Vec2::Y, &|_| false);
    // An open end (tunnel mouth) keeps only the wall beyond the bore's lateral span.
    let bore_half = default_tunnels().bore_width_m * 0.5;
    let end_span = |open_end: bool| if open_end { (track_mid + bore_half, plat_z1) } else { (track_z, plat_z1) };
    let (z0, z1) = end_span(open[0]);
    wall_run(out, st, Vec2::new(px0, z0), Vec2::new(px0, z1), p, Vec2::X, &|_| false);
    let (z0, z1) = end_span(open[1]);
    wall_run(out, st, Vec2::new(px1, z0), Vec2::new(px1, z1), p, -Vec2::X, &|_| false);
    // Pillars (R47-02): the same six spots as their colliders, listed in `subway_pillars.rs`.
    for c in pillar_centres(st) {
        out.push((PILLAR, c, room_yaw));
    }
}

/// One wall line from `from` to `to` (station frame): wall segments every 2 m with a tile panel in
/// front (`inward`), skipping the centres `skip` returns true for. Segments are spaced to fit.
fn wall_run(
    out: &mut Vec<(&'static str, Vec3, f32)>,
    st: &SubwayStation,
    from: Vec2,
    to: Vec2,
    y: f32,
    inward: Vec2,
    skip: &dyn Fn(Vec2) -> bool,
) {
    let span = to - from;
    let len = span.length();
    if len <= 0.0 {
        return;
    }
    let dir = span / len;
    let n = (len / SEG_M).ceil().max(1.0) as i32;
    let step = len / n as f32;
    let yaw = if dir.x.abs() > 0.5 { st.yaw } else { st.yaw + FRAC_PI_2 };
    for k in 0..n {
        let c = from + dir * (step * (k as f32 + 0.5));
        if skip(c) {
            continue;
        }
        let w = |local: Vec2| {
            let world = st.to_world(local);
            Vec3::new(world.x, y, world.y)
        };
        out.push((SEGMENT, w(c), yaw));
        out.push((WALL, w(c + inward * PANEL_OFFSET_M), yaw));
    }
}

