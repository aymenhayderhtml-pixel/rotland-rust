//! New Halden subway stations (R46a): the pure station layout, loaded from `data/subway.json`.
//!
//! Station frame: `lx` runs along the platform and `lz` runs from the platform toward the kiosk
//! side, in metres from the station centre. The frame is turned by a quarter turn (`yaw`) so the
//! whole station sits on the world axes and its shafts sit on the 2 m terrain grid.

use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

use glam::Vec2;
use serde::Deserialize;

use crate::metro::layout::{MetroBlock, MetroLayout};

/// Terrain cell size in metres (same grid as `physics::CHUNK_CELL`).
pub const TERRAIN_CELL_M: f32 = 2.0; // new: DECISIONS 2026-11-28 (same grid as physics CHUNK_CELL)

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayStationDef {
    pub id: String,
    pub name: String,
    /// Grid block `[ix, iz]` the station sits on.
    pub block: [i32; 2],
    pub yaw_deg: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayDepths {
    pub hall_floor_m: f32,
    pub platform_floor_m: f32,
    pub hall_height_m: f32,
    pub platform_height_m: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwaySizes {
    pub hall_m: [f32; 2],
    pub platform_m: [f32; 2],
    pub stair_opening_m: [f32; 2],
    pub kiosk_m: [f32; 2],
    pub train_cars: u32,
    pub car_length_m: f32,
    pub car_width_m: f32,
    pub car_height_m: f32,
    pub door_gap_m: f32,
    pub door_height_m: f32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayPlan {
    pub kiosk_centres_m: [[f32; 2]; 2],
    pub hall_centre_m: [f32; 2],
    pub platform_centre_m: [f32; 2],
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayFlagPoses {
    pub kiosk_front_m: f32,
    pub hall_turnstile_m: f32,
    pub platform_stair_m: f32,
    pub train_door_m: f32,
    pub eye_height_m: f32,
}

/// Solid box of each subway pillar (`data/subway.json` `pillar`).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayPillar {
    /// Side of the square collider box (plinth and cap of the pillar model).
    pub width_m: f32,
    /// Box height above the floor (the top of the pillar cap).
    pub height_m: f32,
}

/// The whole of `data/subway.json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubwayLayout {
    pub map_label: String,
    pub stations: Vec<SubwayStationDef>,
    pub depths: SubwayDepths,
    pub sizes: SubwaySizes,
    pub plan: SubwayPlan,
    pub underground_below_m: f32,
    pub tunnel_rubble_height_m: f32,
    /// Pillar collider size (R47-02).
    pub pillar: SubwayPillar,
    pub wall_thickness_m: f32,
    pub flag_poses: SubwayFlagPoses,
}

impl SubwayLayout {
    /// Parses and checks `subway.json` text.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let layout: SubwayLayout =
            serde_json::from_str(json).map_err(|e| format!("subway.json: {e}"))?;
        layout.validate()?;
        Ok(layout)
    }

    fn validate(&self) -> Result<(), String> {
        if self.stations.is_empty() {
            return Err("subway.json: at least one station is required".into());
        }
        let d = self.depths;
        let s = self.sizes;
        let positive = [
            d.hall_floor_m,
            d.platform_floor_m,
            d.hall_height_m,
            d.platform_height_m,
            s.hall_m[0],
            s.hall_m[1],
            s.platform_m[0],
            s.platform_m[1],
            s.stair_opening_m[0],
            s.stair_opening_m[1],
            s.kiosk_m[0],
            s.kiosk_m[1],
            s.car_length_m,
            s.car_width_m,
            s.car_height_m,
            s.door_gap_m,
            s.door_height_m,
            self.wall_thickness_m,
            self.pillar.width_m,
            self.pillar.height_m,
        ];
        if positive.iter().any(|v| v.is_nan() || *v <= 0.0) || s.train_cars == 0 {
            return Err("subway.json: depths and sizes must be above zero".into());
        }
        if d.platform_floor_m <= d.hall_floor_m {
            return Err("subway.json: the platform must be below the ticket hall".into());
        }
        if s.car_length_m * s.train_cars as f32 > s.platform_m[0] {
            return Err("subway.json: the train does not fit the platform".into());
        }
        self.validate_plan()
    }

    /// Kiosks must sit inside the hall, on the 2 m grid, and the stair run must match its opening.
    fn validate_plan(&self) -> Result<(), String> {
        let (s, p) = (self.sizes, self.plan);
        let hall_z0 = p.hall_centre_m[1] - s.hall_m[1] * 0.5;
        let hall_z1 = p.hall_centre_m[1] + s.hall_m[1] * 0.5;
        let on_grid = |v: f32| {
            let cells = v / TERRAIN_CELL_M;
            (cells - cells.round()).abs() < 1e-4
        };
        for c in p.kiosk_centres_m {
            let (x0, x1) = (c[0] - s.kiosk_m[0] * 0.5, c[0] + s.kiosk_m[0] * 0.5);
            let (z0, z1) = (c[1] - s.kiosk_m[1] * 0.5, c[1] + s.kiosk_m[1] * 0.5);
            if x0.abs().max(x1.abs()) > s.hall_m[0] * 0.5 || z0 < hall_z0 || z1 > hall_z1 {
                return Err("subway.json: a kiosk must sit inside the ticket hall".into());
            }
            if ![x0, x1, z0, z1].into_iter().all(on_grid) {
                return Err("subway.json: kiosk edges must sit on the 2 m terrain grid".into());
            }
        }
        let platform_z1 = p.platform_centre_m[1] + s.platform_m[1] * 0.5;
        // The walkable ramp spans the whole gap, so the flight model may not be longer than it.
        let gap = hall_z0 - platform_z1;
        if s.stair_opening_m[1] > gap + 1e-3 || s.door_height_m > s.car_height_m {
            return Err("subway.json: stairOpeningM[1] must fit the gap, doorHeightM must fit the car".into());
        }
        Ok(())
    }
}

/// Cached layout loaded from `data/subway.json` (via `paths::repo_path`).
pub fn default_subway() -> &'static SubwayLayout {
    static CACHE: OnceLock<SubwayLayout> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path("data/subway.json");
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        SubwayLayout::from_json(&json).expect("data/subway.json must be valid")
    })
}

/// One street entrance: the kiosk, and its shaft cut in the terrain (world XZ, metres).
#[derive(Debug, Clone, PartialEq)]
pub struct SubwayShaft {
    /// Kiosk centre on the ground.
    pub kiosk: Vec2,
    /// World yaw in radians (a quarter turn, same as the station).
    pub yaw: f32,
    /// Cut rectangle: the kiosk footprint rounded outward to the terrain grid.
    pub cut_min: Vec2,
    pub cut_max: Vec2,
}

/// One built station. Positions are world XZ; heights are absolute world Y.
#[derive(Debug, Clone, PartialEq)]
pub struct SubwayStation {
    pub id: String,
    pub name: String,
    pub centre: Vec2,
    /// World yaw in radians: 0, a quarter turn, a half turn or three quarters.
    pub yaw: f32,
    /// Street ground height (the flat metro ground).
    pub ground_y: f32,
    pub hall_floor_y: f32,
    pub platform_floor_y: f32,
    /// Kiosk centres (same as `shafts[i].kiosk`).
    pub entrances: [Vec2; 2],
    pub shafts: Vec<SubwayShaft>,
    /// Union of hall, platform, stair and shafts, in world XZ.
    pub footprint_min: Vec2,
    pub footprint_max: Vec2,
    /// Underground rooms (hall, platform, the strip between them) as cut rectangles in world XZ.
    /// Terrain and grass are removed here so the earth does not poke through the rooms.
    pub room_cuts: Vec<(Vec2, Vec2)>,
    pub hall_centre: Vec2,
    pub platform_centre: Vec2,
    /// Centre of each train car on the platform floor (world XZ).
    pub train_car_centres: Vec<Vec2>,
    /// The data this station was built from (geometry numbers, see `subway_walk.rs`).
    pub layout: SubwayLayout,
}

impl SubwayStation {
    /// Station frame point (metres, see the module doc) to world XZ.
    pub fn to_world(&self, local: Vec2) -> Vec2 {
        // Quarter turns: round the trig to exact -1, 0 or 1 so the axes stay exact.
        let (c, s) = (self.yaw.cos().round(), self.yaw.sin().round());
        self.centre + Vec2::new(local.x * c - local.y * s, local.x * s + local.y * c)
    }
}

/// Every station of the city, built from the block grid and `data/subway.json`.
pub fn subway_stations(layout: &MetroLayout) -> Vec<SubwayStation> {
    subway_stations_from(layout, default_subway())
}

/// Like `subway_stations`, for an explicit data set (tests use it to try candidate blocks).
pub(crate) fn subway_stations_from(layout: &MetroLayout, data: &SubwayLayout) -> Vec<SubwayStation> {
    data.stations
        .iter()
        .filter_map(|def| {
            let block = nearest_block(layout, def.block[0], def.block[1])?;
            Some(build_station(layout, data, def, block))
        })
        .collect()
}

/// The block at `(ix, iz)`, or the present block nearest to it (dropped corners are missing).
fn nearest_block(layout: &MetroLayout, ix: i32, iz: i32) -> Option<&MetroBlock> {
    layout
        .blocks
        .iter()
        .min_by_key(|b| (b.ix - ix).abs() + (b.iz - iz).abs())
}

fn build_station(
    layout: &MetroLayout,
    data: &SubwayLayout,
    def: &SubwayStationDef,
    block: &MetroBlock,
) -> SubwayStation {
    let mid = (block.rect.0 + block.rect.1) * 0.5;
    let world = layout.site.to_world(mid);
    let yaw = quarter_turn(layout.site.yaw + def.yaw_deg.to_radians());
    let centre = Vec2::new(snap_to_grid(world.x), snap_to_grid(world.y));
    let depths = data.depths;
    let ground_y = layout.site.ground_y;
    let mut station = SubwayStation {
        id: def.id.clone(),
        name: def.name.clone(),
        centre,
        yaw,
        ground_y,
        hall_floor_y: ground_y - depths.hall_floor_m,
        platform_floor_y: ground_y - depths.platform_floor_m,
        entrances: [Vec2::ZERO; 2],
        shafts: Vec::new(),
        footprint_min: Vec2::ZERO,
        footprint_max: Vec2::ZERO,
        room_cuts: Vec::new(),
        hall_centre: Vec2::ZERO,
        platform_centre: Vec2::ZERO,
        train_car_centres: Vec::new(),
        layout: data.clone(),
    };
    let sizes = data.sizes;
    let plan = data.plan;
    station.hall_centre = station.to_world(Vec2::from(plan.hall_centre_m));
    station.platform_centre = station.to_world(Vec2::from(plan.platform_centre_m));
    for (i, k) in plan.kiosk_centres_m.into_iter().enumerate() {
        let (min, max) = world_bounds(&station, Vec2::from(k), Vec2::from(sizes.kiosk_m));
        let cut_min = (min / TERRAIN_CELL_M).floor() * TERRAIN_CELL_M;
        let cut_max = (max / TERRAIN_CELL_M).ceil() * TERRAIN_CELL_M;
        let kiosk = station.to_world(Vec2::from(k));
        station.entrances[i] = kiosk;
        station.shafts.push(SubwayShaft { kiosk, yaw, cut_min, cut_max });
    }
    let track_z = platform_track_z(data);
    // The stair ramp spans the whole gap between the hall edge and the platform edge.
    let gap = plan.hall_centre_m[1] - sizes.hall_m[1] * 0.5
        - (plan.platform_centre_m[1] + sizes.platform_m[1] * 0.5);
    let stair_z = plan.hall_centre_m[1] - sizes.hall_m[1] * 0.5 - gap * 0.5;
    // The platform rectangle includes the track bed where the train parks.
    let hall_b = world_bounds(&station, Vec2::from(plan.hall_centre_m), Vec2::from(sizes.hall_m));
    let platform_b = world_bounds(
        &station,
        Vec2::new(plan.platform_centre_m[0], (track_z + plan.platform_centre_m[1] + sizes.platform_m[1] * 0.5) * 0.5),
        Vec2::new(sizes.platform_m[0], plan.platform_centre_m[1] + sizes.platform_m[1] * 0.5 - track_z),
    );
    let strip_b = world_bounds(&station, Vec2::new(plan.platform_centre_m[0], stair_z), Vec2::new(sizes.platform_m[0], gap));
    station.room_cuts = vec![hall_b, platform_b, strip_b];
    let parts = [hall_b, platform_b, world_bounds(&station, Vec2::new(0.0, stair_z), Vec2::new(sizes.stair_opening_m[0], gap))];
    let mut min = Vec2::splat(f32::MAX);
    let mut max = Vec2::splat(f32::MIN);
    let shaft_parts = station.shafts.iter().map(|s| (s.cut_min, s.cut_max));
    for (a, b) in parts.into_iter().chain(shaft_parts) {
        min = min.min(a);
        max = max.max(b);
    }
    station.footprint_min = min;
    station.footprint_max = max;
    let first_car = plan.platform_centre_m[0] - sizes.car_length_m * sizes.train_cars as f32 * 0.5;
    station.train_car_centres = (0..sizes.train_cars)
        .map(|i| {
            let x = first_car + sizes.car_length_m * (i as f32 + 0.5);
            station.to_world(Vec2::new(x, track_z + sizes.car_width_m * 0.5))
        })
        .collect();
    station
}

/// Track-side edge of the platform (train side), in the station frame.
pub(crate) fn platform_track_z(data: &SubwayLayout) -> f32 {
    data.plan.platform_centre_m[1] - data.sizes.platform_m[1] * 0.5 - data.sizes.car_width_m
}

/// World AABB of a station-frame rectangle (centre and full size).
fn world_bounds(st: &SubwayStation, centre: Vec2, size: Vec2) -> (Vec2, Vec2) {
    let half = size * 0.5;
    let corners = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
    ];
    let mut min = Vec2::splat(f32::MAX);
    let mut max = Vec2::splat(f32::MIN);
    for c in corners {
        let w = st.to_world(centre + c);
        min = min.min(w);
        max = max.max(w);
    }
    (min, max)
}

/// Snaps a world coordinate to the terrain grid (the station centre sits on an even grid point).
fn snap_to_grid(v: f32) -> f32 {
    (v / TERRAIN_CELL_M).round() * TERRAIN_CELL_M
}

/// The nearest quarter turn to `yaw`, in `[0, 2*PI)`.
fn quarter_turn(yaw: f32) -> f32 {
    let k = (yaw / FRAC_PI_2).round() as i32;
    k.rem_euclid(4) as f32 * FRAC_PI_2
}

/// True when `p` (world XZ) is inside the station's footprint.
fn in_footprint(st: &SubwayStation, p: Vec2) -> bool {
    p.x >= st.footprint_min.x
        && p.x <= st.footprint_max.x
        && p.y >= st.footprint_min.y
        && p.y <= st.footprint_max.y
}

/// True when `p` (world XZ) is over an underground room of any station (hall, platform or strip).
pub fn in_station_rooms(stations: &[SubwayStation], p: Vec2) -> bool {
    stations.iter().any(|st| st.room_cuts.iter().any(|&(lo, hi)| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y))
}

/// True when a world point is underground in a station: inside the footprint and more than
/// `undergroundBelowM` under the street. This is the lighting rule (R46a dark stations).
pub fn station_contains_underground(st: &SubwayStation, p: glam::Vec3) -> bool {
    p.y < st.ground_y - st.layout.underground_below_m && in_footprint(st, Vec2::new(p.x, p.z))
}

/// The station whose footprint holds world XZ `p`, if any.
pub fn station_at(stations: &[SubwayStation], p: Vec2) -> Option<&SubwayStation> {
    stations.iter().find(|s| in_footprint(s, p))
}
