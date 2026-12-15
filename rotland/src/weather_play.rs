//! Game-loop weather wrapper: simulation state, biome-aware ticking, fog/sky lighting overrides,
//! save snapshot conversion, and particle rendering.

use engine::render::weather::{WeatherParams, WeatherRenderer};
use engine::render::Camera;
use engine::{FrameTarget, Gpu};
use glam::{Vec2, Vec3};
use game::wetness::{rain_strength, Wetness, WetnessConfig};
use save::systems::world::WeatherSaveData;
use world::generator::WorldGenerator;
use world::weather::front::{weather_for, FrontConfig};
use world::weather::{WeatherData, WeatherKind, WeatherState};

use crate::light::{self, WeatherLight};

const MIN_DRAW_INTENSITY: f32 = 1e-3; // new: DECISIONS 2026-11-25

/// Maps a [`WeatherKind`] to the shader `kind_index` (`0` clear .. `4` fog).
pub fn weather_kind_index(kind: WeatherKind) -> u32 {
    match kind {
        WeatherKind::Clear => 0,
        WeatherKind::Rain => 1,
        WeatherKind::Snow => 2,
        WeatherKind::Sandstorm => 3,
        WeatherKind::Fog => 4,
        // new: DECISIONS 2026-12-06 (R88 storm draws the rain streaks; the darker tint and wind make it a storm)
        WeatherKind::Storm => 1,
    }
}

/// Maps weather kind to the shader `kind_index`, drawing snow flakes instead of rain streaks during a blizzard.
pub fn weather_particle_kind_index(kind: WeatherKind, blizzard: bool) -> u32 {
    if blizzard && matches!(kind, WeatherKind::Snow | WeatherKind::Storm) {
        weather_kind_index(WeatherKind::Snow)
    } else {
        weather_kind_index(kind)
    }
}

/// Active weather system for the running game session.
pub struct WeatherPlay {
    pub state: WeatherState,
    pub data: WeatherData,
    pub renderer: WeatherRenderer,
    forced: Option<WeatherKind>,
    /// R88: the world seed (fronts and puddles come from it).
    seed: i32,
    /// R88: storm fronts over the days (None: the old random spells).
    fronts: Option<FrontConfig>,
    /// R88: wetness of the ground (not saved; a loaded world starts from the weather).
    wetness: Wetness,
    wet_cfg: WetnessConfig,
}

impl WeatherPlay {
    /// Creates a new weather controller backed by `data/weather.json` and a GPU particle renderer.
    pub fn new(gpu: &Gpu, seed: i32, data: WeatherData) -> Self {
        let fronts = match FrontConfig::load() {
            Ok(c) => Some(c),
            Err(e) => {
                log::error!("weather fronts: {e}");
                None
            }
        };
        let wet_cfg = WetnessConfig::load().unwrap_or_else(|e| panic!("failed to load data/wetness.json: {e}"));
        Self {
            seed,
            fronts,
            wetness: Wetness::dry(),
            wet_cfg,
            state: WeatherState::new(seed),
            data,
            renderer: WeatherRenderer::new(gpu, engine::target::SCENE_FORMAT, engine::gpu::DEPTH_FORMAT),
            forced: None,
        }
    }

    /// Forces `kind` at full intensity (`1.0`) for the rest of the run (used by `--weather=<kind>`).
    pub fn force(&mut self, kind: WeatherKind) {
        self.forced = Some(kind);
        self.state.kind = kind;
        self.state.intensity = 1.0;
        let wind_speed = self.kind_wind(kind);
        self.state.wind = Vec2::new(wind_speed, 0.0);
    }

    /// Advances the weather unless locked by `--weather`. `day_f` is the game day with the hour as a
    /// fraction (day 1 at 00:00 is 0.0); `hour` is the clock; `season_weather` is the season's
    /// weight per weather kind (V10 W1). R88: the storm fronts set the weather
    /// from the day; without fronts the old random spells run. Wetness rises in rain and dries in sun.
    pub fn tick(
        &mut self,
        dt_game: f32,
        player_pos: Vec3,
        generator: &WorldGenerator,
        day_f: f32,
        hour: f32,
        season_weather: [f32; WeatherKind::COUNT],
    ) {
        let biome = generator.biome(player_pos.x, player_pos.z);
        if self.forced.is_none() {
            match &self.fronts {
                Some(cfg) => {
                    let front = world::weather::front::sample(cfg, self.seed, day_f);
                    let (kind, intensity) = weather_for(cfg, &front, biome.key());
                    // V10 W1: the season scales the front (no snow in summer, heavier in winter).
                    let (kind, intensity) = world::seasons::adjust_weather(&season_weather, kind, intensity);
                    let angle = (kind != WeatherKind::Clear).then_some(front.wind_angle);
                    self.state.follow_front(kind, intensity, angle, dt_game, &self.data);
                }
                None => {
                    // V10 W1: the season reweights the biome's weather table from weather.json.
                    let data = self.data.with_weight_multipliers(&season_weather);
                    self.state.update(dt_game, biome, &data);
                }
            }
        }
        let rain = rain_strength(&self.wet_cfg, self.state.kind, self.state.intensity);
        let sunny = (6.0..19.0).contains(&hour);
        self.wetness.step(dt_game, rain, sunny, &self.wet_cfg);
    }

    /// R88: the world seed.
    pub fn seed(&self) -> i32 {
        self.seed
    }

    /// R88: wetness of the ground, 0..1.
    pub fn wetness(&self) -> f32 {
        self.wetness.value()
    }

    /// R88: how much the wet ground darkens (0 dry .. `wet_look_darken` soaked).
    pub fn wet_darken(&self) -> f32 {
        self.wetness.darken(&self.wet_cfg)
    }

    /// R88: sets the wetness (scenes; the weather then dries or wets it from there).
    pub fn set_wetness(&mut self, value: f32) {
        self.wetness.set(value);
    }

    /// R89: true while rain or a storm is falling (fire goes out in it).
    pub fn raining(&self) -> bool {
        rain_strength(&self.wet_cfg, self.state.kind, self.state.intensity) > 0.0
    }

    /// R88: the wind now (x, z in m/s), for the zombies' smell and sound.
    pub fn wind(&self) -> Vec2 {
        self.state.wind
    }

    /// Builds GPU shader parameters for the current weather frame.
    pub fn params(&self, camera_pos: Vec3, time: f32, blizzard: bool) -> WeatherParams {
        WeatherParams {
            kind_index: weather_particle_kind_index(self.state.kind, blizzard),
            intensity: self.state.intensity,
            wind: [self.state.wind.x, self.state.wind.y],
            tint: self.kind_tint(self.state.kind),
            camera_pos: [camera_pos.x, camera_pos.y, camera_pos.z],
            time,
        }
    }

    /// Computes fog distance scaling and biome/weather colour tints for [`crate::light::at_hour_weather`].
    pub fn light_overrides(&self, player_pos: Vec3, generator: &WorldGenerator) -> WeatherLight {
        let sample = generator.biome_sample(player_pos.x, player_pos.z);
        let biome_def = generator.biome_registry().get(sample.primary);
        let intensity = if self.state.kind == WeatherKind::Clear {
            0.0
        } else {
            self.state.intensity
        };
        WeatherLight {
            fog_mult: self.state.fog_mult(),
            weather_tint: Vec3::from(self.kind_tint(self.state.kind)),
            intensity,
            biome_fog_tint: light::rgb_u8_to_vec3(biome_def.fog_tint),
            biome_outer: sample.outer,
            ..WeatherLight::default()
        }
    }

    /// Current sight visibility factor (`0..1`) for zombie senses.
    pub fn visibility(&self) -> f32 {
        self.state.visibility()
    }

    /// Current noise masking factor (`0..1`) for zombie senses.
    pub fn noise_mask(&self) -> f32 {
        self.state.noise_mask()
    }

    /// Snapshots the active weather for world save serialization.
    pub fn to_save(&self) -> WeatherSaveData {
        WeatherSaveData {
            kind: self.state.kind.key().to_string(),
            intensity: self.state.intensity,
            wind: [self.state.wind.x, self.state.wind.y],
        }
    }

    /// Restores weather from a saved world snapshot (`None` loads as clear weather).
    pub fn apply_save(&mut self, saved: Option<&WeatherSaveData>) {
        if self.forced.is_some() {
            return;
        }
        match saved {
            Some(w) => {
                self.state.kind = WeatherKind::from_key(&w.kind).unwrap_or(WeatherKind::Clear);
                self.state.intensity = w.intensity.clamp(0.0, 1.0);
                self.state.wind = Vec2::from(w.wind);
            }
            None => {
                self.state.kind = WeatherKind::Clear;
                self.state.intensity = 0.0;
                self.state.wind = Vec2::ZERO;
            }
        }
    }

    /// Draws weather particles after the water pass when active weather is visible.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        time: f32,
        blizzard: bool,
    ) {
        if self.state.kind == WeatherKind::Clear || self.state.intensity <= MIN_DRAW_INTENSITY {
            return;
        }
        let params = self.params(camera.position, time, blizzard);
        let view_proj = camera.view_proj(target.aspect());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("weather"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.scene,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.renderer.draw(&mut pass, &gpu.queue, view_proj, &params);
    }

    fn kind_tint(&self, kind: WeatherKind) -> [f32; 3] {
        self.data.kind(kind).tint
    }

    fn kind_wind(&self, kind: WeatherKind) -> f32 {
        self.data.kind(kind).wind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_draws_snow_particles_during_blizzard() {
        assert_eq!(weather_particle_kind_index(WeatherKind::Storm, false), 1);
        assert_eq!(weather_particle_kind_index(WeatherKind::Storm, true), 2);
        assert_eq!(weather_particle_kind_index(WeatherKind::Snow, false), 2);
        assert_eq!(weather_particle_kind_index(WeatherKind::Snow, true), 2);
        assert_eq!(weather_particle_kind_index(WeatherKind::Rain, true), 1);
    }
}
