//! Final 3D render passes (lit world, sky/water/weather, particles, post tonemap) and batch recycling.

use engine::render::post::{PostOptions, PostParams, PostPass};
use engine::render::{Camera, DrawItem, Lighting, LitRenderer, SkinnedBatch};
use engine::{FrameTarget, Gpu};
use glam::{Mat4, Vec3};

use super::super::state::{SessionState, WorldState};
use super::post;
use crate::boat_world::BoatWorld;
use crate::particle_fx::ParticleFx;
use crate::sky_play::SkyPlay;
use crate::weather_play::WeatherPlay;

/// Split-borrowed inputs for executing the 3D render passes and post-processing.
pub(super) struct DrawPassesCtx<'a> {
    pub renderer: &'a mut LitRenderer,
    pub camera: &'a Camera,
    pub bones: &'a [Mat4],
    pub boats: Option<&'a BoatWorld>,
    pub player: Vec3,
    pub sky: Option<&'a SkyPlay>,
    pub underground: bool,
    pub weather: &'a mut Option<WeatherPlay>,
    pub world: &'a WorldState,
    pub session: &'a SessionState,
    pub particle_fx: &'a mut ParticleFx,
    pub post: Option<&'a PostPass>,
    pub post_options: &'a PostOptions,
    pub post_params: PostParams,
    /// Inside the mine: no sky, water or weather (the mine's own lighting and cave only).
    pub mine_inside: bool,
    /// V3 W5: winter blizzard active (draws snow particles even during Storm).
    pub blizzard: bool,
}

/// Draws the 3D world, sky/water/weather, particles, and post pass, then drops items and recycles batches.
pub(super) fn draw_passes(
    gpu: &Gpu,
    target: &FrameTarget,
    encoder: &mut wgpu::CommandEncoder,
    ctx: DrawPassesCtx<'_>,
    lighting: Lighting,
    items: Vec<DrawItem<'_>>,
    main: Vec<SkinnedBatch<'_>>,
    shadow: Vec<SkinnedBatch<'_>>,
) {
    #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
    let mark = engine::gpu_timing::begin(encoder, "world 3D");
    ctx.renderer.draw(
        gpu,
        target,
        encoder,
        ctx.camera,
        &lighting,
        &items,
        &main,
        &shadow,
        ctx.bones,
    );
    engine::gpu_timing::end(encoder, mark);
    let boat_lids = crate::boat_lid::lid_triangles_for_scene(
        ctx.boats,
        ctx.world.world_gen.as_ref().and_then(|g| g.lake()),
    );
    if !ctx.mine_inside {
        post::draw_sky_water_weather(
            gpu,
            target,
            encoder,
            ctx.camera,
            &lighting,
            ctx.sky,
            ctx.underground,
            ctx.weather,
            ctx.world,
            ctx.player,
            ctx.session.time,
            &boat_lids,
            ctx.blizzard,
        );
    }
    // R85: sparks, smoke, dust and fire after the weather
    ctx.particle_fx.draw(gpu, target, encoder, ctx.camera);
    if let Some(post_pass) = ctx.post {
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark = engine::gpu_timing::begin(encoder, "post tonemap");
        post_pass.draw(gpu, target, encoder, &post::with_look(ctx.post_params), ctx.post_options);
        engine::gpu_timing::end(encoder, mark);
    }
    drop(items);
    crate::props::recycle_batches(main, shadow);
}
