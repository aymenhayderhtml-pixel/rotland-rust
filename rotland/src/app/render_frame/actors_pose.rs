//! Skeletal posing for NPCs, survivors, shopkeepers, zombies (with gore), wildlife, dogs, horses, and teammates.

use engine::render::SkinnedBatch;
use glam::{Mat4, Vec3};

use super::super::state::PlaySide;
use crate::mine::MineFrameInfo;
use crate::camp_npcs::CampNpcs;
use crate::character_lod;
use crate::companion_model::CompanionModels;
use crate::dog_view::DogView;
use crate::gunsmith_play::GunsmithWorld;
use crate::horse_view::HorseView;
use crate::rescue_view::RescueView;
use crate::wildlife::Wildlife;
use crate::zombies::gore_state::GoreDraws;
use crate::zombies::Zombies;

/// Split-borrowed actor views needed for posing without overlapping `player_visual`.
pub(super) struct ActorsPoseCtx<'a, 'b> {
    pub camp_npcs: Option<&'a CampNpcs>,
    pub rescue_view: Option<&'a RescueView>,
    pub gunsmith_world: &'a GunsmithWorld,
    pub zombies: Option<&'a Zombies>,
    pub wildlife: Option<&'a Wildlife>,
    pub dogs: Option<&'a DogView>,
    pub horses: Option<&'a HorseView>,
    pub team_models: Option<&'a CompanionModels>,
    pub raider_models: Option<&'a crate::raiders::RaiderModels>,
    pub player: Vec3,
    pub play: &'b PlaySide,
    pub camera_pos: Vec3,
    pub bones: &'b mut Vec<Mat4>,
    /// Graphics preset detail distance scale (V22-T3).
    pub lod_scale: f32,
    /// Inside mode: actors outside the mine are not drawn (see `MineFrameInfo::keeps_actor`).
    pub mine: &'b MineFrameInfo,
    /// Terrain height sampler for distant marching horde stand-ins (V3 W5).
    pub world_gen: Option<&'a world::WorldGenerator>,
}

/// Inside mode only: drops the instances whose position the mine says not to draw, and the batches left empty.
fn keep_in_mine(batches: &mut Vec<SkinnedBatch<'_>>, mine: &MineFrameInfo) {
    if !mine.inside {
        return;
    }
    for batch in batches.iter_mut() {
        batch.instances.retain(|inst| {
            let m = inst.model;
            mine.keeps_actor(Vec3::new(m[3][0], m[3][1], m[3][2]))
        });
    }
    batches.retain(|batch| !batch.instances.is_empty());
}

/// Poses all non-player characters and animals, pushes their main and shadow batches, and returns zombie gore draws.
/// Characters are split into detail levels by their distance to the camera; only near ones cast shadows.
pub(super) fn pose_actors<'a>(
    ctx: ActorsPoseCtx<'a, '_>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) -> GoreDraws {
    let camera = ctx.camera_pos;
    let cfg = &character_lod::config().scaled(ctx.lod_scale);
    let mut actors = ctx
        .camp_npcs
        .map(|c| c.pose(Some(ctx.player), ctx.bones))
        .unwrap_or_default();
    if let (Some(rv), Some(rescue)) = (ctx.rescue_view, ctx.play.rescue.as_ref()) {
        actors.extend(rv.pose(rescue.active_spots(), ctx.player, ctx.bones));
    }
    actors.extend(
        ctx.gunsmith_world
            .pose_shopkeepers(ctx.player, ctx.bones),
    );
    // R87: wound marks, stumps and flying limb pieces are collected while the zombies are posed.
    let mut gore_draws = GoreDraws::default();
    let (mut zombies, mut zombie_shadow) = ctx
        .zombies
        .map(|z| z.pose(ctx.camera_pos, ctx.bones, &mut gore_draws, ctx.lod_scale))
        .unwrap_or_default();
    keep_in_mine(&mut zombies, ctx.mine);
    keep_in_mine(&mut zombie_shadow, ctx.mine);
    if !ctx.mine.inside
        && let (Some(zombies_ref), Some(world_gen)) = (ctx.zombies, ctx.world_gen)
    {
        let standins = crate::war_hordes::collect_standins(
            &ctx.play.region_play,
            ctx.play.clock.day,
            ctx.play.hour,
            ctx.player,
            &|x, z| world_gen.height(x, z),
        );
        if let Some(batch) = zombies_ref.pose_far_standins(&standins, ctx.bones) {
            zombies.push(batch);
        }
    }
    actors.extend(
        ctx.wildlife
            .map(|w| w.pose(ctx.bones))
            .unwrap_or_default(),
    );
    actors.extend(
        ctx.dogs
            .map(|d| d.pose(ctx.bones))
            .unwrap_or_default(),
    );
    actors.extend(
        ctx.horses
            .map(|h| h.pose(ctx.bones))
            .unwrap_or_default(),
    );
    if let Some(models) = ctx.team_models {
        actors.extend(models.pose(&ctx.play.team.figures, ctx.bones));
    }
    if let Some(models) = ctx.raider_models {
        actors.extend(models.pose(ctx.play.raiders.as_ref(), ctx.bones));
    }
    keep_in_mine(&mut actors, ctx.mine);
    for batch in actors {
        shadow.extend(character_lod::shadow_batch(&batch, camera, cfg));
        main.extend(character_lod::split_by_lod(batch, camera, cfg));
    }
    main.extend(zombies);
    shadow.extend(zombie_shadow);
    gore_draws
}
