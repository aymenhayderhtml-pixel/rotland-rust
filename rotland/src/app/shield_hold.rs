//! Off-hand shield wiring (V10 C7-WIRE): raise with right mouse, and block melee bites from the front.

use std::sync::OnceLock;

use engine::Input;
use glam::Vec3;
use winit::event::MouseButton;

use super::state::{ActorsState, PlaySide};
use crate::shields::held::{block_bites as block_bites_held, shield_in_bag, sync_held};
use crate::shields::config::ShieldsConfig;

fn shields_cfg() -> &'static ShieldsConfig {
    static CFG: OnceLock<ShieldsConfig> = OnceLock::new();
    CFG.get_or_init(|| ShieldsConfig::from_repo().unwrap_or_default())
}

/// Keeps the off-hand shield in step with the bag. Right mouse raises it, but not while a gun or bow is in hand
/// (right mouse aims those).
pub(in crate::app) fn step_shield(
    input: &Input,
    captured: bool,
    dead: bool,
    downed: bool,
    in_car: bool,
    actors: &mut ActorsState,
    play: &PlaySide,
) {
    let bag_id = play.play.as_ref().and_then(|p| shield_in_bag(&p.inventory, shields_cfg()));
    let ranged = actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| w.is_gun() || w.is_bow());
    let raise = captured && !dead && !downed && !in_car && !ranged && input.mouse_held(MouseButton::Right);
    sync_held(&mut actors.shield, bag_id.as_deref(), shields_cfg(), raise);
}

/// Melee bites after a raised off-hand shield. Front hits lose `melee_block` share of their damage.
pub(in crate::app) fn block_bites(actors: &mut ActorsState, bites: &[f32], hit_from: Option<Vec3>) -> Vec<f32> {
    let (Some(p), Some(from)) = (actors.player_ctrl.as_ref(), hit_from) else {
        return bites.to_vec();
    };
    // AGENTS rule 5: forward = (-sin yaw, -cos yaw) on the ground plane.
    let forward = [-p.yaw.sin(), -p.yaw.cos()];
    let to = from - actors.player;
    block_bites_held(&mut actors.shield, shields_cfg(), forward, [to.x, to.z], bites)
}
