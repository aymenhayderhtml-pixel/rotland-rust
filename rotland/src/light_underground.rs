//! Underground lighting for the New Halden subway (R46a). Pure: no GPU.
//!
//! Under a station the sun, moon, sky, ambient light and fog go dark. The flashlight spot is left
//! alone, so it is the only light down there. Values come from `data/subway_dark.json`.

use engine::render::{Lighting, SpotLight};
use glam::{Vec2, Vec3};
use serde::Deserialize;
use world::metro::subway::{SubwayStation, station_contains_underground};
use world::metro::tunnel::{SubwayTunnel, tunnel_contains_underground};

/// Dark values for underground (`data/subway_dark.json`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubwayDarkConfig {
    pub sun_energy: f32,
    pub moon_energy: f32,
    pub ambient_energy: f32,
    pub sky_top: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub fog_begin: f32,
    pub fog_end: f32,
    pub fog_color: [f32; 3],
    /// Background sky and ground paint strength (0 = black): wall gaps must not show daylight.
    pub sky_strength: f32,
    /// Shown once per descent when the player is underground with the flashlight off.
    pub hint_text: String,
    /// The station's ceiling lamps (dim, warm), lit while the player is underground.
    pub station_lamps: StationLampConfig,
}

/// Ceiling lamps over a station hall (`stationLamps` in `data/subway_dark.json`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationLampConfig {
    /// Lamp spots from the hall centre, in the station frame (metres, x along the platform).
    pub offsets_m: Vec<[f32; 2]>,
    /// Lamp height above the hall floor (m).
    pub ceiling_m: f32,
    pub rgb: [f32; 3],
    pub range_m: f32,
    pub energy: f32,
    pub angle_deg: f32,
}

impl SubwayDarkConfig {
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// Reads `data/subway_dark.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/subway_dark.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}

/// Sets the scene light to the underground values. The spot (flashlight) is not touched.
/// Calling it twice gives the same result as calling it once.
pub fn underground_lighting(lighting: &mut Lighting, cfg: &SubwayDarkConfig) {
    lighting.sun_energy = cfg.sun_energy;
    lighting.moon_energy = cfg.moon_energy;
    lighting.ambient_energy = cfg.ambient_energy;
    lighting.sky_top = Vec3::from(cfg.sky_top);
    lighting.sky_horizon = Vec3::from(cfg.sky_horizon);
    lighting.fog_begin = cfg.fog_begin;
    lighting.fog_end = cfg.fog_end;
    lighting.fog_color = Vec3::from(cfg.fog_color);
    lighting.sky_strength = cfg.sky_strength;
}

/// True when `p` is inside any station's underground part (see `station_contains_underground`).
pub fn is_underground(stations: &[SubwayStation], p: Vec3) -> bool {
    stations.iter().any(|st| station_contains_underground(st, p))
}

/// True when `p` is underground in a station or in a subway tunnel (R46b). `is_underground` is unchanged.
pub fn underground_in_subway(stations: &[SubwayStation], tunnels: &[SubwayTunnel], p: Vec3) -> bool {
    is_underground(stations, p) || tunnels.iter().any(|t| tunnel_contains_underground(t, p))
}

/// The ceiling lamps of one station, in world metres. Empty when the station has no lamp spots.
pub fn station_lamp_lights(st: &SubwayStation, cfg: &StationLampConfig) -> Vec<SpotLight> {
    cfg.offsets_m
        .iter()
        .map(|o| {
            // Station frame offset to world XZ (the rotation of `to_world`, without the centre)
            let turned = st.to_world(Vec2::from(*o)) - st.centre;
            SpotLight {
                position: Vec3::new(st.hall_centre.x + turned.x, st.hall_floor_y + cfg.ceiling_m, st.hall_centre.y + turned.y),
                direction: Vec3::NEG_Y,
                range: cfg.range_m,
                angle_deg: cfg.angle_deg,
                color: Vec3::from_array(cfg.rgb),
                energy: cfg.energy,
            }
        })
        .collect()
}
