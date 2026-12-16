//! Frame lighting setup: camera kick, flashlight, weather, fog, haze, subway, headlights, flashes, and lamps.

use std::sync::Arc;

use engine::render::{Camera, DrawItem, Lighting, SpotLight};
use glam::Vec3;
use world::WorldGenerator;

use super::super::state::{ActorsState, SessionState};
use crate::car_lights;
use crate::car_visuals::CarMarkers;
use crate::explosion_view::ExplosionView;
use crate::gun_feel_view::GunFeelView;
use crate::lamp_view::SmallLights;
use crate::light;
use crate::metro_play::MetroPlay;
use crate::metro_subway::SubwayState;
use crate::mine::MineFrameInfo;
use crate::play::PlayState;
use crate::props::{Placed, PropLibrary};
use crate::sky_play::SkyPlay;
use crate::weather_play::WeatherPlay;
use rotland_ui::graphics_presets::ViewDistance;

/// Split-borrowed state needed to compute frame lighting without conflicting with `renderer` or `placed`.
pub(super) struct LightingCtx<'items, 'a> {
    pub camera: &'a mut Camera,
    pub flashlight_on: bool,
    /// Right mouse held: aiming, so a fitted under-barrel weapon light shines.
    pub aiming: bool,
    pub car_markers: CarMarkers,
    pub gun_feel: &'a GunFeelView,
    pub explosion_view: &'a ExplosionView,
    pub library: &'a PropLibrary,
    pub lamp_count: usize,
    /// V10 W7: true for a street lamp that died with the world age (see world_aging_view).
    pub lamp_dead: &'a dyn Fn([f32; 3]) -> bool,
    /// Fog distances from the graphics preset (V22-T3).
    pub view: ViewDistance,
    pub lamp_debug: &'a mut Vec<(Vec3, f32)>,
    pub world_gen: Option<&'a Arc<WorldGenerator>>,
    pub actors: &'a ActorsState,
    pub play_hour: f32,
    /// V10 W1: snow cover 0..1 from the season (0 keeps every colour).
    pub season_snow: f32,
    /// V3 W5: active winter blizzard strength (`0..=1`).
    pub blizzard_strength: f32,
    pub play_weather: Option<&'a WeatherPlay>,
    pub play_sky: Option<&'a SkyPlay>,
    pub play_metro: Option<&'items MetroPlay>,
    pub play_subway: &'a mut SubwayState,
    pub play_hint_text: &'a mut Option<String>,
    pub play_state: Option<&'a PlayState>,
    /// V10-W2: powered floodlights for this frame (already capped by the data).
    pub power_lights: &'a [SpotLight],
    pub session: &'a SessionState,
    /// The mine's frame answer (inside mode dims the sky, adds mine lamps, drops the skyline).
    pub mine: &'a MineFrameInfo,
}

/// Builds frame lighting, appends skyline draw items, updates underground hint and lamp debug state.
pub(super) fn build_lighting<'items, 'placed>(
    ctx: LightingCtx<'items, '_>,
    items: &mut Vec<DrawItem<'items>>,
    placed: impl Iterator<Item = &'placed Placed> + Clone,
) -> (Lighting, SmallLights) {
    if let Some(rig) = ctx.actors.camera_rig.as_ref()
        && ctx.session.anim_shot.pose.is_none()
    {
        rig.apply_kick(ctx.camera);
    }
    let spot = ctx.flashlight_on.then(|| {
        // Held at the camera, pointing where it looks (Godot hangs it on the camera)
        light::flashlight(ctx.camera.position, ctx.camera.forward())
    });
    let mut wl = match (ctx.play_weather, ctx.world_gen) {
        (Some(weather), Some(generator)) => weather.light_overrides(ctx.actors.player, generator),
        _ => light::WeatherLight::default(),
    };
    wl.fog_mult *= crate::blizzard::fog_mult_scale(ctx.blizzard_strength);
    wl.base_fog_begin = ctx.view.fog_begin;
    wl.base_fog_end = ctx.view.fog_end;
    let mut lighting = light::at_hour_weather(ctx.play_hour, spot, wl);
    // C5: a fitted under-barrel weapon light adds a narrow cone while aiming.
    if let Some(ps) = ctx.play_state
        && let Some(gun) = ps.gun.as_ref()
        && let Some(weapon_spot) = crate::attachment_view::weapon_light(
            &gun.id,
            ps.equipped_mods(),
            &ps.attachments,
            ctx.aiming,
            ctx.camera.position,
            ctx.camera.forward(),
        )
        && let Some(slot) = lighting.spots.iter_mut().find(|s| s.is_none())
    {
        *slot = Some(weapon_spot);
    }
    // R75: wind for the sway of grass, bushes and leaves (time, weather wind; data/wind.json).
    let wind_now = ctx.play_weather.map_or([0.0, 0.0], |w| [w.state.wind.x, w.state.wind.y]);
    (lighting.wind, lighting.wind2) = rotland_ui::wind::cached().uniforms(ctx.session.time, wind_now);
    // R88: wet ground darkens (data/wetness.json wet_look_darken)
    lighting.wetness = ctx.play_weather.map_or(0.0, |w| w.wet_darken());
    if let (Some(sky), Some(generator)) = (ctx.play_sky, ctx.world_gen) {
        sky.apply_biome_fog(&mut lighting, ctx.actors.player, generator);
    }
    // V10-W3: the Blood Moon reddens the sky and fog from dusk.
    if let Some(ps) = ctx.play_state
        && let Some((tint, strength)) = ps.camp.nights.blood_moon_sky()
    {
        light::apply_blood_moon(&mut lighting, tint, strength);
    }
    // New Halden's grey-green haze near the city, then the far skyline (main pass only, see fog_scale)
    if let (Some(metro), Some(generator)) = (ctx.play_metro, ctx.world_gen) {
        crate::metro_haze::apply(
            &mut lighting,
            ctx.actors.player,
            generator.metro_layout().map(|l| &l.site),
            &metro.haze,
        );
    }
    // After the haze: high cameras (rooftops) see farther
    if let Some(generator) = ctx.world_gen {
        let cam = ctx.camera.position;
        light::lift_fog_for_height(&mut lighting, cam.y - generator.height(cam.x, cam.z));
    }
    // R46a: underground the sun and sky go dark; the flashlight is the only light. Shows the
    // "Too dark" hint once per descent when the flashlight is off.
    if let Some(text) = ctx.play_subway.update(ctx.world_gen.map(Arc::as_ref), ctx.actors.player, ctx.flashlight_on) {
        *ctx.play_hint_text = Some(text);
    }
    if ctx.play_subway.underground
        && let Some(cfg) = ctx.play_subway.dark_config()
    {
        crate::light_underground::underground_lighting(&mut lighting, cfg);
    }
    if ctx.mine.inside
        && let Some(dark) = ctx.mine.dark.as_deref()
    {
        crate::light_underground::underground_lighting(&mut lighting, dark);
    }
    // V10 W1: winter snow whitens up-facing ground and foliage in the lit shader; none underground.
    let underground = ctx.mine.inside || ctx.play_subway.underground;
    lighting.snow = if underground { 0.0 } else { ctx.season_snow.clamp(0.0, 1.0) };
    if let Some(metro) = ctx.play_metro.filter(|_| !ctx.mine.inside) {
        let fog_scale = crate::metro_play::skyline_fog_scale(metro.haze.skyline_fog_end, lighting.fog_end);
        items.extend(metro.skyline.draw_items(fog_scale));
    }
    // The nearest car with its lights on lights the road (Godot CarLights); the renderer has 3 spots
    if let Some(cars) = &ctx.actors.cars
        && let Some(car) = cars
            .live_cars()
            .filter(|c| c.lights_on)
            .min_by(|a, b| {
                a.body
                    .position
                    .distance(ctx.actors.player)
                    .total_cmp(&b.body.position.distance(ctx.actors.player))
            })
    {
        let [l, r] = car_lights::headlight_spots(
            car.draw_state().world_matrix,
            ctx.car_markers.headlight_l,
            ctx.car_markers.headlight_r,
            true,
            &cars.config,
        );
        lighting.spots[1] = l;
        lighting.spots[2] = r;
    }
    if let Some(flash) = ctx.gun_feel.flash_light() {
        light::add_flash_light(&mut lighting, flash);
    }
    if let Some(flash) = ctx.explosion_view.flash_light()
        && let Some(slot) = lighting.spots.iter_mut().find(|s| s.is_none())
    {
        *slot = Some(flash);
    }
    // R76: small lights at night (campfires, street lamps, burning cars), nearest first, from the same placed props
    let camp_fires = ctx.play_state.map(|p| p.camp.campfires.campfires()).unwrap_or(&[]);
    let small = crate::lamp_view::frame_lights(
        ctx.library,
        placed,
        camp_fires,
        ctx.play_hour,
        ctx.session.time,
        ctx.camera.position,
        ctx.lamp_count,
        ctx.lamp_dead,
    );
    // Inside the mine the mine lamps replace the small outdoor lights (nearest first).
    let lamp_src: &[SpotLight] = if ctx.mine.inside { &ctx.mine.lamps } else { &small.lights };
    // Underground in a station its ceiling lamps come first (data/subway_dark.json stationLamps)
    let station_lamps = ctx.play_subway.lamps();
    for (dst, src) in lighting.lamps.iter_mut().zip(station_lamps.iter().chain(lamp_src.iter())) {
        *dst = Some(*src);
    }
    // V10-W2: powered floodlights take the next free lamp slots (at most 4, from data/power.json).
    for src in ctx.power_lights {
        if let Some(slot) = lighting.lamps.iter_mut().find(|s| s.is_none()) {
            *slot = Some(*src);
        }
    }
    *ctx.lamp_debug = small.lights.iter().map(|l| (l.position, l.range)).collect();
    (lighting, small)
}
