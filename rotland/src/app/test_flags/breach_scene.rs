//! R84 scene helper: a small pen of walls around the player, with one window (or door, barricade)
//! in the front wall. The window carries boards and damage, and a crowd of walkers presses on it
//! from outside, so the only way in is through that part.

use std::f32::consts::FRAC_PI_2;

use game::building::breach::max_hp;
use game::building::PlacedPart;
use game::yaw_forward;
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};
use crate::scene::setup::BreachSetup;

/// One wall segment is 2 m long. data: build_parts.json gridSize
const SEG_M: f32 = 2.0;
/// Distance from the player to the front wall (metres). new: DECISIONS 2026-12-06 (room to swing a bat)
const PEN_FRONT_M: f32 = 3.0;
/// Distance from the player to the back wall (metres). new: DECISIONS 2026-12-06
const PEN_BACK_M: f32 = -2.0;
/// Distance from the player to each side wall (metres). new: DECISIONS 2026-12-06
const PEN_SIDE_M: f32 = 3.0;
/// Distance between neighbouring zombies in the crowd (metres). new: DECISIONS 2026-12-06 (packed in front of the window)
const CROWD_SPACING_M: f32 = 0.25;
/// How far outside the front wall the crowd stands (metres). new: DECISIONS 2026-12-06 (touching the wall)
const CROWD_OUTSIDE_M: f32 = 1.0;

/// Builds the pen, the window in its front wall, and the crowd from the scene's `setup.breach`.
pub(super) fn apply_breach_scene(world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, setup: &BreachSetup) {
    let Some(cfg) = play.breach.cfg.clone() else {
        return;
    };
    let Some(wgen) = world.world_gen.as_ref() else {
        return;
    };
    let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
    let forward = yaw_forward(yaw);
    let side = Vec3::new(forward.z, 0.0, -forward.x);
    let ground = |x: f32, z: f32| world.physics.ground_height(x, z).unwrap_or_else(|| wgen.height(x, z));
    let at = |u: f32, v: f32| {
        let p = actors.player + side * u + forward * v;
        Vec3::new(p.x, ground(p.x, p.z), p.z)
    };
    let part_name = setup.part.clone().unwrap_or_else(|| "wall_window".to_string());
    let pushers = setup.pushers.unwrap_or(0);
    let boards = setup.boards.unwrap_or(0);
    let hp_frac = setup.hp_frac.unwrap_or(1.0);
    let Some(wall_hp) = play.build_mode.config.get("wall").map(|d| d.hp) else {
        return;
    };
    let Some(part_hp) = play.build_mode.config.get(&part_name).map(|d| d.hp) else {
        return;
    };

    // Pen walls: front (with the window at its middle), back, and two sides (turned a quarter)
    let mut walls: Vec<(f32, f32, bool)> = Vec::new();
    for u in [-SEG_M, 0.0, SEG_M] {
        walls.push((u, PEN_FRONT_M, true));
        walls.push((u, PEN_BACK_M, true));
    }
    for v in [-1.0, 1.0, PEN_FRONT_M] {
        walls.push((-PEN_SIDE_M, v, false));
        walls.push((PEN_SIDE_M, v, false));
    }
    for (u, v, along) in walls {
        let is_window = along && u == 0.0 && v == PEN_FRONT_M;
        let pos = at(u, v);
        let (part, hp) = if is_window {
            (part_name.clone(), max_hp(part_hp, boards, &cfg) * hp_frac)
        } else {
            ("wall".to_string(), wall_hp)
        };
        play.build_mode.base.place_part(PlacedPart {
            part,
            position: pos,
            yaw: if along { yaw } else { yaw + FRAC_PI_2 },
            hp,
            boards: if is_window { boards } else { 0 },
            ..Default::default()
        });
    }
    play.breach.scene_pushers = Some(pushers);

    let (Some(_), Some(zombies)) = (play.play.as_ref(), actors.zombies.as_mut()) else {
        return;
    };
    for i in 0..pushers {
        let lateral = (i as f32 - (pushers as f32 - 1.0) / 2.0) * CROWD_SPACING_M;
        zombies.spawn_kind("walker", at(lateral, PEN_FRONT_M + CROWD_OUTSIDE_M));
    }
}
