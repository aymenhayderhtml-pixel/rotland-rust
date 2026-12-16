//! Subway glue for the game loop (R46a): which station the player is in, whether they are
//! underground, and the one-time "Too dark" hint per descent. Pure rules live in
//! `light_underground` and `world::metro::subway`; this file only keeps the per-player state.

use engine::render::SpotLight;
use glam::{Vec2, Vec3};
use world::WorldGenerator;
use world::metro::subway::{SubwayStation, station_at};
use world::metro::tunnel::{SubwayTunnel, subway_tunnels, tunnel_at};

use crate::light_underground::{SubwayDarkConfig, station_lamp_lights, underground_in_subway};

/// Per-player subway state, refreshed once per frame.
#[derive(Default)]
pub struct SubwayState {
    /// Built once from the metro layout (None until the world has a city).
    stations: Option<Vec<SubwayStation>>,
    /// The tunnels between the stations (R46b), built with the stations.
    tunnels: Vec<SubwayTunnel>,
    /// Loaded once from `data/subway_dark.json` (None when the file is missing or broken).
    dark: Option<SubwayDarkConfig>,
    /// True while the player is underground in a station (the stat `underground`).
    pub underground: bool,
    /// Station id under the player (the stat `subwayStation`), None on the street.
    pub station_id: Option<String>,
    /// Tunnel id under the player (the stat `subwayTunnel`, R46b), None outside a tunnel bore.
    pub tunnel_id: Option<String>,
    /// The hint was shown during this descent (reset when back on the street).
    hint_shown: bool,
    /// The ceiling lamps of the station the player is under (empty on the street).
    lamps: Vec<SpotLight>,
}

impl SubwayState {
    /// Refreshes the state for this frame. Returns the hint text when it must be shown now.
    pub fn update(&mut self, generator: Option<&WorldGenerator>, player: Vec3, flashlight_on: bool) -> Option<String> {
        if self.stations.is_none()
            && let Some(world_gen) = generator
        {
            let stations = world_gen.subway_stations();
            self.tunnels = subway_tunnels(&stations);
            self.stations = Some(stations);
        }
        let stations = self.stations.as_deref().unwrap_or(&[]);
        self.underground = underground_in_subway(stations, &self.tunnels, player);
        let station = station_at(stations, Vec2::new(player.x, player.z));
        self.station_id = station.map(|s| s.id.clone());
        self.tunnel_id = tunnel_at(&self.tunnels, player).map(|t| t.id.clone());
        if self.dark.is_none() {
            self.dark = SubwayDarkConfig::from_repo().ok();
        }
        self.lamps = match (self.underground, station, self.dark.as_ref()) {
            (true, Some(st), Some(cfg)) => station_lamp_lights(st, &cfg.station_lamps),
            _ => Vec::new(),
        };
        let due = hint_due(&mut self.hint_shown, self.underground, flashlight_on);
        self.dark.as_ref().filter(|_| due).map(|c| c.hint_text.clone())
    }

    /// The tunnels of this city (empty until the world is known).
    pub fn tunnels(&self) -> &[SubwayTunnel] {
        &self.tunnels
    }

    /// The stations of this city (empty until the world is known).
    pub fn stations(&self) -> &[SubwayStation] {
        self.stations.as_deref().unwrap_or(&[])
    }

    /// The station's ceiling lamps this frame (empty unless underground in a station).
    pub fn lamps(&self) -> &[SpotLight] {
        &self.lamps
    }

    /// The dark values, once loaded (None when `data/subway_dark.json` could not be read).
    pub fn dark_config(&self) -> Option<&SubwayDarkConfig> {
        self.dark.as_ref()
    }
}

/// The once-per-descent rule: true on the frame the player is underground with the flashlight off
/// and the hint has not been shown yet in this descent. Going back to the street re-arms it.
pub fn hint_due(shown: &mut bool, underground: bool, flashlight_on: bool) -> bool {
    if !underground {
        *shown = false;
        return false;
    }
    if flashlight_on || *shown {
        return false;
    }
    *shown = true;
    true
}
