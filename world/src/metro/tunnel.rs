//! New Halden subway tunnels (R46b): the pure tunnel layout, numbers from `data/subway.json`.
//!
//! A tunnel joins a platform end of one station to a platform end of another, at the track
//! centre. Its centreline is a straight lead-out from each mouth and one straight run between the
//! lead-outs (two gentle bends). The floor is the platform floor (flat). Lateral offsets are metres
//! from the centreline: `+` is the walkway side (world +z), `-` is the far wall (the wreck and the
//! service door). Path building is in `tunnel_path.rs`; colliders in `tunnel_walk.rs`.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use crate::metro::subway::{SubwayLayout, SubwayStation};
use crate::metro::tunnel_path::{Run, locate, run_for, runs, total_len, world, yaw_for_dir};

/// Lateral reach used when locating a point (widest tunnel part: the room outer wall at 7.6 m).
pub(crate) const LOCATE_MAX_LAT_M: f32 = 8.0; // new: DECISIONS 2026-11-28 (widest tunnel part plus margin)

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TunnelPair {
    pub id: String,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TunnelCrateCounts {
    pub service: u32,
    pub wreck: u32,
}

/// The `tunnels` block of `data/subway.json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TunnelLayout {
    pub bore_width_m: f32,
    pub bore_height_m: f32,
    pub piece_length_m: f32,
    pub mouth_lead_m: f32,
    pub walkway_width_m: f32,
    pub walkway_raise_m: f32,
    pub rail_gauge_m: f32,
    pub wreck_length_m: f32,
    pub wreck_width_m: f32,
    pub wreck_tilt_deg: f32,
    pub gap_m: f32,
    pub wreck_clear_m: f32,
    pub wreck_fraction: f32,
    pub door_fraction: f32,
    pub door_width_m: f32,
    pub door_height_m: f32,
    pub room_length_m: f32,
    pub room_depth_m: f32,
    pub room_height_m: f32,
    pub zombie_fractions: Vec<f32>,
    pub signal_every_m: f32,
    pub puddle_count: u32,
    pub crate_counts: TunnelCrateCounts,
    pub tunnel_walk_limit_s: f32,
    pub max_bend_deg: f32,
    pub curve_samples: usize,
    pub pairs: Vec<TunnelPair>,
}

#[derive(Deserialize)]
struct TunnelFile {
    tunnels: TunnelLayout,
}

impl TunnelLayout {
    /// Parses and checks the `tunnels` block (the whole `subway.json` text is passed in).
    pub fn from_json(json: &str) -> Result<Self, String> {
        let file: TunnelFile =
            serde_json::from_str(json).map_err(|e| format!("subway.json tunnels: {e}"))?;
        file.tunnels.validate()?;
        Ok(file.tunnels)
    }

    fn validate(&self) -> Result<(), String> {
        let positive = [
            self.bore_width_m,
            self.bore_height_m,
            self.piece_length_m,
            self.mouth_lead_m,
            self.walkway_width_m,
            self.walkway_raise_m,
            self.wreck_length_m,
            self.wreck_width_m,
            self.gap_m,
            self.wreck_clear_m,
            self.door_width_m,
            self.door_height_m,
            self.room_length_m,
            self.room_depth_m,
            self.room_height_m,
            self.signal_every_m,
        ];
        if positive.iter().any(|v| v.is_nan() || *v <= 0.0) {
            return Err("subway.json tunnels: sizes must be above zero".into());
        }
        if self.walkway_width_m >= self.bore_width_m || self.wreck_width_m >= self.bore_width_m {
            return Err("subway.json tunnels: walkway and wreck must fit the bore".into());
        }
        if self.door_fraction <= 0.0 || self.door_fraction >= 1.0 {
            return Err("subway.json tunnels: doorFraction must be between 0 and 1".into());
        }
        if self.pairs.is_empty() {
            return Err("subway.json tunnels: at least one pair is required".into());
        }
        if self.curve_samples < 2 || self.max_bend_deg <= 0.0 {
            return Err("subway.json tunnels: curveSamples >= 2 and maxBendDeg > 0".into());
        }
        Ok(())
    }
}

/// Cached tunnel block from `data/subway.json` (via `paths::repo_path`).
pub fn default_tunnels() -> &'static TunnelLayout {
    static CACHE: OnceLock<TunnelLayout> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path("data/subway.json");
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        TunnelLayout::from_json(&json).expect("data/subway.json tunnels must be valid")
    })
}

/// The derailed car across the bore. `centre` is on the centreline at the wreck's path fraction.
#[derive(Debug, Clone, PartialEq)]
pub struct TunnelWreck {
    pub centre: Vec3,
    pub yaw: f32,
    pub length_m: f32,
    pub tilt_deg: f32,
    /// The walkway-side gap the walker must fit through (the required minimum, `gapM`).
    pub gap_m: f32,
}

/// The service door on the far wall. `at` is the floor point at the centre of the opening.
#[derive(Debug, Clone, PartialEq)]
pub struct TunnelDoor {
    pub at: Vec3,
    pub yaw: f32,
}

/// One built tunnel. Positions are world XYZ; `centreline[0].y` is the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct SubwayTunnel {
    pub id: String,
    pub from: String,
    pub to: String,
    pub centreline: Vec<Vec3>,
    pub bore_width_m: f32,
    pub bore_height_m: f32,
    /// +1.0 means the walkway is on world +z (always, by construction).
    pub walkway_side_z: f32,
    pub doors: Vec<TunnelDoor>,
    pub wreck: TunnelWreck,
    /// Floor point at the centre of the service room.
    pub room_centre: Vec3,
    /// Street ground height of the station the tunnel starts from (flat metro ground).
    pub street_y: f32,
    /// The tunnel numbers this tunnel was built with.
    pub data: TunnelLayout,
    /// The station numbers (wall thickness, car height, underground depth) it was built with.
    pub subway: SubwayLayout,
}

/// Every tunnel of the city, from the data pairs. A pair whose station is missing is skipped.
pub fn subway_tunnels(stations: &[SubwayStation]) -> Vec<SubwayTunnel> {
    subway_tunnels_from(stations, default_tunnels())
}

/// Like `subway_tunnels`, for explicit numbers (tests use it).
pub(crate) fn subway_tunnels_from(stations: &[SubwayStation], data: &TunnelLayout) -> Vec<SubwayTunnel> {
    data.pairs
        .iter()
        .filter_map(|pair| {
            let a = stations.iter().find(|s| s.id == pair.from)?;
            let b = stations.iter().find(|s| s.id == pair.to)?;
            Some(build_tunnel(pair, a, b, data))
        })
        .collect()
}

fn build_tunnel(pair: &TunnelPair, a: &SubwayStation, b: &SubwayStation, data: &TunnelLayout) -> SubwayTunnel {
    let centreline = crate::metro::tunnel_path::centreline(a, b, data);
    let rs = runs(&centreline);
    let total = total_len(&rs);
    let floor = centreline[0].y;
    let half = data.bore_width_m * 0.5;
    let wall = a.layout.wall_thickness_m;
    let door_s = total * data.door_fraction;
    let wreck_s = total * data.wreck_fraction;
    let door_run: &Run = run_for(&rs, door_s);
    let wreck_run: &Run = run_for(&rs, wreck_s);
    SubwayTunnel {
        id: pair.id.clone(),
        from: pair.from.clone(),
        to: pair.to.clone(),
        bore_width_m: data.bore_width_m,
        bore_height_m: data.bore_height_m,
        walkway_side_z: 1.0,
        doors: vec![TunnelDoor {
            at: world(&rs, door_s, -half, floor),
            yaw: yaw_for_dir(door_run.dir),
        }],
        wreck: TunnelWreck {
            centre: world(&rs, wreck_s, 0.0, floor),
            yaw: yaw_for_dir(wreck_run.dir),
            length_m: data.wreck_length_m,
            tilt_deg: data.wreck_tilt_deg,
            gap_m: data.gap_m,
        },
        room_centre: world(&rs, door_s, -(half + wall + data.room_depth_m * 0.5), floor),
        street_y: a.ground_y,
        data: data.clone(),
        subway: a.layout.clone(),
        centreline,
    }
}

/// Arc-length position (metres from the start mouth) of the floor point at `f` of the path.
pub fn point_at_fraction(t: &SubwayTunnel, f: f32) -> Vec3 {
    let rs = runs(&t.centreline);
    world(&rs, total_len(&rs) * f, 0.0, t.centreline[0].y)
}

/// Total length of the centreline in metres.
pub fn tunnel_length_m(t: &SubwayTunnel) -> f32 {
    total_len(&runs(&t.centreline))
}

/// Number of 16 m pieces (the last one may be shorter).
pub fn piece_count(t: &SubwayTunnel) -> usize {
    (tunnel_length_m(t) / t.data.piece_length_m).ceil() as usize
}

/// Arc-length span `[start, end]` of piece `k` (metres from the start mouth).
pub fn piece_span(t: &SubwayTunnel, k: usize) -> (f32, f32) {
    let step = t.data.piece_length_m;
    let total = tunnel_length_m(t);
    let s0 = k as f32 * step;
    (s0, (s0 + step).min(total))
}

/// True when `p` lies inside the service room behind the door (lateral `[-(bore + wall + depth), -bore]`
/// and within the room length of the door).
pub(crate) fn in_room(t: &SubwayTunnel, s: f32, lat: f32) -> bool {
    let half = t.bore_width_m * 0.5;
    let total = tunnel_length_m(t);
    let door_s = total * t.data.door_fraction;
    let wall = t.subway.wall_thickness_m;
    let outer = half + wall + t.data.room_depth_m + wall;
    lat <= -half && lat >= -outer && (s - door_s).abs() <= t.data.room_length_m * 0.5
}

/// True when a world point is underground in a tunnel: inside the bore or the service room, and more
/// than `undergroundBelowM` under the street. This is the lighting rule for tunnels (R46b).
pub fn tunnel_contains_underground(t: &SubwayTunnel, p: Vec3) -> bool {
    if p.y >= t.street_y - t.subway.underground_below_m {
        return false;
    }
    let rs = runs(&t.centreline);
    let Some((s, lat)) = locate(&rs, Vec2::new(p.x, p.z)) else {
        return false;
    };
    lat.abs() <= t.bore_width_m * 0.5 || in_room(t, s, lat)
}

/// The tunnel whose bore holds world point `p` (floor to just above the ceiling), if any.
pub fn tunnel_at(tunnels: &[SubwayTunnel], p: Vec3) -> Option<&SubwayTunnel> {
    tunnels.iter().find(|t| {
        let rs = runs(&t.centreline);
        let floor = t.centreline[0].y;
        let in_height = p.y >= floor - t.subway.wall_thickness_m && p.y <= floor + t.bore_height_m;
        let Some((_, lat)) = locate(&rs, Vec2::new(p.x, p.z)) else {
            return false;
        };
        in_height && lat.abs() <= t.bore_width_m * 0.5
    })
}
