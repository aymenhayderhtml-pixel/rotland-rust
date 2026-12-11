//! Off-hand shield wiring (V10 C7-WIRE): raise with right mouse, and block melee bites from the front.

use std::sync::OnceLock;

use engine::Input;
use glam::Vec3;
use winit::event::MouseButton;

use super::state::{ActorsState, PlaySide};
use crate::shields::held::{block_bites_cost, shield_in_bag, sync_held, HeldShield};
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
    let bag_id = play
        .play
        .as_ref()
        .and_then(|p| shield_in_bag(&p.inventory, shields_cfg(), p.hotbar.slot_count()));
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
    let (out, cost) = block_bites_cost(&mut actors.shield, shields_cfg(), forward, [to.x, to.z], bites);
    // Each blocked hit costs stamina (data/shields.json staminaPerHit).
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.stamina.current = (p.stamina.current - cost).max(0.0);
    }
    out
}

/// Walk speed multiplier from a raised riot shield (1.0 when lowered or no shield).
pub(in crate::app) fn walk_mul(shield: &Option<HeldShield>) -> f32 {
    let Some((id, st)) = shield.as_ref() else {
        return 1.0;
    };
    shields_cfg().get(id).map_or(1.0, |def| st.walk_multiplier(def))
}
