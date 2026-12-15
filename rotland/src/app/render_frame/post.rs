//! Night-vision tint and the sky, water and weather passes after the 3D draw.

use engine::render::post::PostParams;
use engine::render::{Camera, Lighting};
use engine::FrameTarget;
use engine::Gpu;

use super::super::state::{PlaySide, WorldState};
use crate::{sky_play::SkyPlay, weather_play::WeatherPlay};
use glam::Vec3;

/// Night-vision settings for the post pass (the boosts config sets the numbers). Night vision also
/// lifts the ambient light in the 3D scene.
pub(super) fn post_params(
    play: &PlaySide,
    session: &super::super::state::SessionState,
    lighting: &mut Lighting,
) -> PostParams {
    if let Some(play_state) = play.play.as_ref() {
        let nvg_strength = play_state.night_vision.strength();
        if nvg_strength > 0.0 {
            let cfg = &play_state.boosts_cfg.night_vision;
            lighting.ambient_energy = lighting.ambient_energy.max(0.08); // new: DECISIONS 2026-11-27
            return PostParams::night_vision(nvg_strength, cfg.gain, cfg.noise, session.time, cfg.tint);
        }
    }
    PostParams::default()
}

/// The tone curve and its exposure from `data/post_look.json` (R74) added to the frame's parameters.
pub(super) fn with_look(params: PostParams) -> PostParams {
    let look = rotland_ui::post_look::cached();
    let curve = look.curve();
    params.with_curve(curve, look.exposure_for(curve))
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
    blizzard: bool,
) {
    // R46b: no clouds underground. They fill every pixel no wall covers (lit by the sun, not the
    // dark values), so any gap in the station shell showed as a pale patch.
    if let Some(sky) = sky.filter(|_| !underground) {
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark = engine::gpu_timing::begin(encoder, "sky clouds");
        sky.draw(
            gpu,
            target,
            encoder,
            camera,
            lighting,
            weather.as_ref().map(|w| &w.state),
        );
        engine::gpu_timing::end(encoder, mark);
    }
    // R50-11: the boat lid goes after the solid objects and before the water, so the water stays out of boats.
    #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
    let mark = engine::gpu_timing::begin(encoder, "boat lid");
    crate::boat_lid_pass::draw(gpu, target, encoder, camera, boat_lids);
    engine::gpu_timing::end(encoder, mark);
    #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
    let mark = engine::gpu_timing::begin(encoder, "water");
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
    engine::gpu_timing::end(encoder, mark);
    if let Some(weather) = weather.as_mut() {
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark = engine::gpu_timing::begin(encoder, "weather");
        weather.draw(gpu, target, encoder, camera, time, blizzard);
        engine::gpu_timing::end(encoder, mark);
    }
}
