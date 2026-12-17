//! World draw items, ground detail, gunsmith scenery, placed props, and main/shadow batching.

use std::sync::Arc;

use engine::render::{Camera, DrawItem, Lighting, ShadowSettings, SkinnedBatch};
use engine::Gpu;
use glam::{Mat4, Vec3};
use world::WorldGenerator;

use super::super::bench::BenchState;
use crate::ground_detail::GroundDetailLayer;
use crate::gunsmith_play::GunsmithWorld;
use crate::metro_play::MetroPlay;
use crate::mine::MineFrameInfo;
use crate::play::PlayState;
use crate::props::lod::LodScale;
use crate::props::{Placed, PropGroup, PropLibrary};
use crate::streaming::Streamer;
use crate::view_cull::{Occluder, OcclusionBuffer, OcclusionStats};

/// Split-borrowed inputs for preparing chunk draw items and world prop updates.
pub(super) struct WorldPropsCtx<'a> {
    pub metro: Option<&'a mut MetroPlay>,
    pub world_gen: Option<&'a Arc<WorldGenerator>>,
    pub physics: &'a mut physics::PhysicsWorld,
    pub player: Vec3,
    pub bones: &'a mut Vec<Mat4>,
    pub pack: Option<&'a pack::ModelPack>,
    pub library: &'a mut PropLibrary,
    pub ground_detail: &'a mut GroundDetailLayer,
    pub gunsmith_world: &'a mut GunsmithWorld,
}

/// Updates skyline, builds terrain draw items, resets bone 0, and updates ground detail and gunsmith props.
/// Inside mode (`info.inside`): no terrain, skyline or ground detail; only the mine is drawn.
pub(super) fn prepare_items_and_props<'a>(
    gpu: &Gpu,
    streamer: &'a Streamer,
    ctx: WorldPropsCtx<'_>,
    mine: Option<&'a mut crate::mine::MineWorld>,
    info: &MineFrameInfo,
) -> Vec<DrawItem<'a>> {
    if let (Some(metro), Some(generator), false) = (ctx.metro, ctx.world_gen, info.inside) {
        metro.update_skyline(&gpu.device, generator, streamer, ctx.player);
    }
    // The mine (MINE-2B) is pumped here (builds, uploads, colliders), then its visible blocks are drawn.
    let mine: Option<&'a crate::mine::MineWorld> = mine.map(|m| {
        m.pump(&gpu.device, ctx.physics, ctx.player);
        m.note_frame(info, ctx.player);
        let shared: &'a crate::mine::MineWorld = m;
        shared
    });
    let mut items: Vec<DrawItem> = if info.inside {
        Vec::new()
    } else {
        streamer
            .chunks_in_order()
            .into_iter()
            .flat_map(|c| {
                let ground = DrawItem { lod: 0, mesh: &c.ground, offset: c.origin, fog_scale: 1.0, baked: None };
                let curbs = c.curbs.as_ref().map(|mesh| DrawItem { lod: 0, mesh, offset: glam::Vec3::ZERO, fog_scale: 1.0, baked: None });
                std::iter::once(ground).chain(curbs)
            })
            .collect()
    };
    if let Some(mine) = mine {
        items.extend(mine.draw_items(info, ctx.player));
    }
    // Joint 0 is the identity: static instanced props use it
    ctx.bones.clear();
    ctx.bones.push(Mat4::IDENTITY);
    if let (Some(pack), Some(world_gen), false) = (ctx.pack, ctx.world_gen, info.inside) {
        ctx.ground_detail.update(
            &gpu.device,
            pack,
            ctx.library,
            world_gen,
            streamer,
            ctx.player,
        );
    }
    if let Some(pack) = ctx.pack {
        ctx.gunsmith_world
            .ensure_bench_placed(&gpu.device, pack, ctx.library);
        // Dealer props and test scenes get their colliders and drawn instances (R52-10)
        ctx.gunsmith_world
            .flush_scenery(&gpu.device, pack, ctx.library, ctx.physics);
    }
    items
}

/// Collects all placed prop instances from chunks, beds, camp upgrades, bench, gunsmith, and ground detail.
pub(super) fn collect_placed<'a>(
    streamer: &'a Streamer,
    beds: &'a [Placed],
    play: Option<&'a PlayState>,
    bench: Option<&'a BenchState>,
    gunsmith_world: &'a GunsmithWorld,
    ground_detail: &'a GroundDetailLayer,
) -> impl Iterator<Item = &'a Placed> + Clone {
    const EMPTY: &[Placed] = &[];
    let bench_placed: &[Placed] = bench
        .map(|b| b.placed_instances.as_slice())
        .unwrap_or(EMPTY);
    let upgrade_placed: &[Placed] = play
        .map(|p| p.camp.upgrade_view.placed())
        .unwrap_or(EMPTY);
    let gunsmith_bench = gunsmith_world.bench_placed();
    streamer
        .chunks_in_order()
        .into_iter()
        .flat_map(|c| c.placed.iter())
        .chain(beds.iter())
        .chain(upgrade_placed.iter())
        .chain(bench_placed.iter())
        .chain(gunsmith_bench)
        .chain(gunsmith_world.scenery_placed().iter())
        .chain(ground_detail.placed().iter())
}

/// Collects the chunk cells (whole groups) plus the few non-chunk extras one by one. The extras are
/// small and, for ground detail, change every frame, so they are not put in a second grid.
pub(super) fn collect_groups<'a>(
    streamer: &'a Streamer,
    beds: &'a [Placed],
    play: Option<&'a PlayState>,
    bench: Option<&'a BenchState>,
    gunsmith_world: &'a GunsmithWorld,
    ground_detail: &'a GroundDetailLayer,
) -> impl Iterator<Item = PropGroup<'a>> {
    const EMPTY: &[Placed] = &[];
    let bench_placed: &[Placed] = bench
        .map(|b| b.placed_instances.as_slice())
        .unwrap_or(EMPTY);
    let upgrade_placed: &[Placed] = play
        .map(|p| p.camp.upgrade_view.placed())
        .unwrap_or(EMPTY);
    let gunsmith_bench = gunsmith_world.bench_placed();
    let chunk_groups = streamer.chunks_in_order().into_iter().flat_map(|c| {
        c.cells.cells.iter().map(move |cell| PropGroup::Cell {
            cell,
            indices: &c.cells.indices[cell.start..cell.start + cell.len],
            placed: &c.placed,
        })
    });
    chunk_groups
        .chain(beds.iter().map(PropGroup::One))
        .chain(upgrade_placed.iter().map(PropGroup::One))
        .chain(bench_placed.iter().map(PropGroup::One))
        .chain(gunsmith_bench.into_iter().map(PropGroup::One))
        .chain(gunsmith_world.scenery_placed().iter().map(PropGroup::One))
        .chain(ground_detail.placed().iter().map(PropGroup::One))
}

/// The nearest solid occluder boxes (tower floors, big buildings) when occlusion is on.
pub(super) fn collect_occluders(
    streamer: &Streamer,
    library: &PropLibrary,
    camera: Vec3,
    on: bool,
) -> Vec<Occluder> {
    if !on {
        return Vec::new();
    }
    let placed = streamer.chunks_in_order().into_iter().flat_map(|c| c.placed.iter());
    crate::view_cull::collect_occluders(placed, library, camera, crate::view_cull::config())
}

/// Computes the sun frustum and batches placed props into main and shadow draw lists.
pub(super) fn build_batches<'a>(
    library: &'a PropLibrary,
    groups: impl Iterator<Item = PropGroup<'a>>,
    occluders: &[Occluder],
    occlusion_on: bool,
    occluded: &mut OcclusionStats,
    camera: &Camera,
    aspect: f32,
    shadows: &ShadowSettings,
    lighting: &Lighting,
    lod_scale: LodScale,
) -> (Vec<SkinnedBatch<'a>>, Vec<SkinnedBatch<'a>>) {
    let shadows_on = shadows.enabled && lighting.sun_energy > 0.01;
    let sun_frustum = shadows_on.then(|| {
        let light_vp = engine::render::shadow::light_view_proj(
            camera,
            lighting.sun_toward,
            shadows,
        );
        engine::render::frustum::Frustum::from_view_proj(&light_vp)
    });
    let occlusion = occlusion_on.then(|| {
        OcclusionBuffer::build(occluders, camera.view_proj(aspect), camera.near, crate::view_cull::config())
    });
    library.batches(
        groups,
        camera,
        aspect,
        shadows.distance,
        sun_frustum.as_ref(),
        occlusion.as_ref(),
        occluded,
        lod_scale,
    )
}
