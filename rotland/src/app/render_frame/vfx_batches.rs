//! VFX and ground-mark batches: campfires, car emissives, flashes, blood, holes, puddles, gore, and metro life.

use engine::render::SkinnedBatch;
use engine::Gpu;
use glam::Vec3;

use super::super::frame_wet::WetWorld;
use super::super::state::PlaySide;
use super::{campfire, emissive};
use crate::blood_marks::{BloodSplatInstance, BloodSplatRenderer};
use crate::bullet_holes::HoleFx;
use crate::campfire_mesh::CampfireMeshes;
use crate::car_visuals::{CarEmissiveMeshes, CarMarkers, CarSmokeSystem};
use crate::explosion_view::ExplosionView;
use crate::gore_view::GoreView;
use crate::gun_feel_view::GunFeelView;
use crate::lamp_view::SmallLights;
use crate::metro_life::MetroLife;
use crate::zombies::gore_state::GoreDraws;

/// Split-borrowed VFX state pushed into the main and shadow batch lists.
pub(super) struct VfxCtx<'a, 'b> {
    pub campfire_meshes: Option<&'a CampfireMeshes>,
    pub play: &'b PlaySide,
    pub play_state: Option<&'a crate::play::PlayState>,
    pub small: &'b SmallLights,
    pub car_draw_states: &'b [game::CarDrawState],
    pub car_markers: CarMarkers,
    pub car_emissives: &'a mut Option<CarEmissiveMeshes>,
    pub car_smoke: &'b mut CarSmokeSystem,
    pub gun_feel: &'a mut GunFeelView,
    pub explosion_view: &'a mut ExplosionView,
    pub blood_pool: &'b game::BloodPool,
    pub hit_feel_cfg: &'b game::HitFeelConfig,
    pub blood_scratch: &'b mut Vec<BloodSplatInstance>,
    pub blood_splat: &'a mut BloodSplatRenderer,
    pub hole_fx: &'a mut HoleFx,
    pub wet: &'a mut WetWorld,
    pub gore_view: &'a mut GoreView,
    pub gore_draws: &'b GoreDraws,
    pub pack: Option<&'b pack::ModelPack>,
    pub metro_life: &'a mut MetroLife,
    pub player: Vec3,
    pub time: f32,
}

/// Pushes campfire flames, car emissives/smoke, floodlights, flashes, decals, gore, and metro life batches.
pub(super) fn push_vfx<'a>(
    gpu: &Gpu,
    ctx: VfxCtx<'a, '_>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    campfire::push_campfires(ctx.campfire_meshes, ctx.play, main, shadow);
    crate::lamp_view::push_burning_flames(ctx.campfire_meshes, &ctx.small.burning_cars, main);
    // Car emissives (self-lit lenses) and smoke VFX: non-shadow-casting batches in the main pass
    if !ctx.car_draw_states.is_empty() || ctx.car_smoke.is_active() {
        let markers = ctx.car_markers;
        let emissives = ctx
            .car_emissives
            .get_or_insert_with(|| CarEmissiveMeshes::new(&gpu.device, &markers));
        emissive::push_car_emissives(emissives, ctx.car_draw_states, ctx.car_smoke, main);
    }
    if let Some(p) = ctx.play_state {
        emissive::push_floodlight_glow(&p.camp.upgrade_view, crate::floodlight_glow::glow_is_night(ctx.play.hour), main);
    }
    ctx.gun_feel.init(&gpu.device);
    ctx.gun_feel.draw_flash(main);
    ctx.explosion_view.draw(&gpu.device, main);
    crate::blood_marks::fill_splat_instances(
        ctx.blood_pool.marks(),
        ctx.hit_feel_cfg.blood_fade_sec,
        ctx.blood_scratch,
    );
    if let Some(batch) = ctx.blood_splat.build_batch(
        &gpu.device,
        ctx.blood_scratch,
        ctx.hit_feel_cfg.blood_y_offset_m,
    ) {
        main.push(batch);
    }
    if let Some(batch) = ctx.hole_fx.batch(&gpu.device) {
        main.push(batch);
    }
    // R88: puddles and footprints on the ground
    if let Some(batch) = ctx.wet.puddles.batch(&gpu.device) {
        main.push(batch);
    }
    if let Some(batch) = ctx.wet.footprints.batch(&gpu.device) {
        main.push(batch);
    }
    // R89: char marks of burnt grass
    let char_color = ctx.wet.fire.char_color();
    if let Some(batch) = super::super::frame_wet::fire_char_batch(&mut ctx.wet.fire_char, &ctx.wet.fire_marks, char_color, &gpu.device) {
        main.push(batch);
    }
    main.extend(ctx.gore_view.batches(&gpu.device, ctx.gore_draws));
    if let Some(pack) = ctx.pack {
        ctx.metro_life.pose(&gpu.device, pack, ctx.player, ctx.time, main);
    }
}
