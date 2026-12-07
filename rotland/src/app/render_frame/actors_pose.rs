//! Skeletal posing for NPCs, survivors, shopkeepers, zombies (with gore), wildlife, dogs, horses, and teammates.

use engine::render::SkinnedBatch;
use glam::{Mat4, Vec3};

use super::super::state::PlaySide;
use crate::camp_npcs::CampNpcs;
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
    pub player: Vec3,
    pub play: &'b PlaySide,
    pub camera_pos: Vec3,
    pub bones: &'b mut Vec<Mat4>,
}

/// Poses all non-player characters and animals, pushes their main and shadow batches, and returns zombie gore draws.
pub(super) fn pose_actors<'a>(
    ctx: ActorsPoseCtx<'a, '_>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) -> GoreDraws {
    let people = ctx
        .camp_npcs
        .map(|c| c.pose(Some(ctx.player), ctx.bones))
        .unwrap_or_default();
    shadow.extend(
        people
            .iter()
            .map(|b| SkinnedBatch {
                mesh: b.mesh,
                instances: b.instances.clone(),
            }),
    );
    main.extend(people);
    if let (Some(rv), Some(rescue)) = (ctx.rescue_view, ctx.play.rescue.as_ref()) {
        let survivors = rv.pose(rescue.active_spots(), ctx.player, ctx.bones);
        shadow.extend(survivors.iter().map(|b| SkinnedBatch {
            mesh: b.mesh,
            instances: b.instances.clone(),
        }));
        main.extend(survivors);
    }
    let keepers = ctx
        .gunsmith_world
        .pose_shopkeepers(ctx.player, ctx.bones);
    shadow.extend(keepers.iter().map(|b| SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(keepers);
    // R87: wound marks, stumps and flying limb pieces are collected while the zombies are posed.
    let mut gore_draws = GoreDraws::default();
    let zombies = ctx
        .zombies
        .map(|z| z.pose(ctx.camera_pos, ctx.bones, &mut gore_draws))
        .unwrap_or_default();
    let mut animals = ctx
        .wildlife
        .map(|w| w.pose(ctx.bones))
        .unwrap_or_default();
    animals.extend(
        ctx.dogs
            .map(|d| d.pose(ctx.bones))
            .unwrap_or_default(),
    );
    animals.extend(
        ctx.horses
            .map(|h| h.pose(ctx.bones))
            .unwrap_or_default(),
    );
    if let Some(models) = ctx.team_models {
        animals.extend(models.pose(&ctx.play.team.figures, ctx.bones));
    }
    shadow.extend(zombies.iter().map(|b| SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(zombies);
    shadow.extend(animals.iter().map(|b| SkinnedBatch {
        mesh: b.mesh,
        instances: b.instances.clone(),
    }));
    main.extend(animals);
    gore_draws
}
