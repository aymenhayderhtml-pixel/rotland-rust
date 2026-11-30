//! Night-vision tint and the sky, water and weather passes after the 3D draw.

use engine::render::{Camera, Lighting};
use engine::FrameTarget;
use engine::Gpu;

use super::super::state::{PlaySide, WorldState};
use crate::{sky_play::SkyPlay, weather_play::WeatherPlay};
use glam::Vec3;

/// Night-vision strength and tint go into the lighting (the boosts config sets the numbers).
pub(super) fn apply_nvg(play: &PlaySide, session: &super::super::state::SessionState, lighting: &mut Lighting) {
    if let Some(play_state) = play.play.as_ref() {
        let nvg_strength = play_state.night_vision.strength();
        if nvg_strength > 0.0 {
            let cfg = &play_state.boosts_cfg.night_vision;
            lighting.nvg = [nvg_strength, cfg.gain, cfg.noise, session.time];
            lighting.nvg_tint = Vec3::from(cfg.tint);
            lighting.ambient_energy = lighting.ambient_energy.max(0.08); // new: DECISIONS 2026-11-27
        }
    }
}

/// Sky (when above ground), water, then weather, drawn after the main pass.
pub(super) fn draw_sky_water_weather(
    gpu: &Gpu,
    target: &FrameTarget,
    encoder: &mut wgpu::CommandEncoder,
    camera: &Camera,
    lighting: &Lighting,
    sky: Option<&SkyPlay>,
    underground: bool,
    weather: &mut Option<WeatherPlay>,
    world: &WorldState,
    player: Vec3,
    time: f32,
    boat_lids: &[Vec3],
) {
    // R46b: no clouds underground. They fill every pixel no wall covers (lit by the sun, not the
    // dark values), so any gap in the station shell showed as a pale patch.
    if let Some(sky) = sky.filter(|_| !underground) {
        sky.draw(
            gpu,
            target,
            encoder,
            camera,
            lighting,
            weather.as_ref().map(|w| &w.state),
        );
    }
    // R50-11: the boat lid goes after the solid objects and before the water, so the water stays out of boats.
    crate::boat_lid_pass::draw(gpu, target, encoder, camera, boat_lids);
    crate::water_view::draw(
        gpu,
        target,
        encoder,
        camera,
        lighting,
        time,
        world,
        player,
    );
    if let Some(weather) = weather.as_mut() {
        weather.draw(gpu, target, encoder, camera, time);
    }
}
