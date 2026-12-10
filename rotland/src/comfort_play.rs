//! Comfort at camp in the game (V10 S4): how cozy the spot near the player is, and the
//! Rested buff it earns.
//!
//! Once a frame this gathers what is near the player while they stand in a settlement:
//! a lit campfire, a roof over the head, furniture props by model id (from
//! `data/comfort.json`) and the player's own placed build parts. The pure rules in
//! `game_camp::comfort` turn that into a 0..15 score and, after `restSeconds` of resting
//! still, the Rested buff (faster stamina regen and skill XP).
//!
//! The state is saved under the `comfort` key.

use std::sync::OnceLock;

use game::comfort::{score, ComfortConfig, ComfortInput, ComfortState};
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};
use crate::props::PropLibrary;

/// Save key of the comfort state (`systems.extra`).
pub const COMFORT_SAVE_ID: &str = "comfort";

/// `data/comfort.json`, read once. None (comfort off) if the file is broken; the game runs on.
pub fn config() -> Option<&'static ComfortConfig> {
    static CFG: OnceLock<Option<ComfortConfig>> = OnceLock::new();
    CFG.get_or_init(|| match ComfortConfig::from_repo() {
        Ok(cfg) => Some(cfg),
        Err(e) => {
            eprintln!("comfort off: {e}");
            None
        }
    })
    .as_ref()
}

/// Once a frame: score the camp spot, tick rest and the buff, and pass the multipliers on
/// (stamina regen and skill XP).
pub fn update(
    dt: f32,
    library: &PropLibrary,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    let Some(cfg) = config() else {
        return;
    };
    // V10 W6 Z6: XP is doubled at night, on top of the meal and Rested bonuses.
    let night_xp_mult = crate::night_chase_play::xp_multiplier(play.hour);
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let Some(world_gen) = world.world_gen.as_deref() else {
        return;
    };
    let Some(player) = actors.player_ctrl.as_ref() else {
        return;
    };
    let at = player.position;
    // V10 W4 B4: a claimed safehouse counts like a settlement for comfort.
    let at_camp = world_gen
        .settlements()
        .iter()
        .any(|s| s.contains(at, 0.0, world_gen.config()))
        || play_state.claims.inside_any(at);
    let indoors = world_gen.indoors(at.x, at.z);
    let fire_lit = play_state
        .camp
        .campfires
        .find_lit_near(at, cfg.radius_m)
        .is_some();
    let resting =
        player.horizontal_speed() <= cfg.rest_speed_mps && player.on_floor && !player.in_deep_water;

    let mut models: Vec<String> = Vec::new();
    if at_camp {
        collect_nearby_models(
            at,
            cfg,
            library,
            world,
            &play.build_mode.base,
            &mut models,
        );
    }
    let model_refs: Vec<&str> = models.iter().map(String::as_str).collect();
    let input = ComfortInput {
        nearby_models: &model_refs,
        indoors,
        fire_lit,
    };
    // V10 W6 B7: placed furniture adds comfort on top of the prop categories.
    let furniture = game::furniture::comfort_at(
        at,
        cfg.radius_m,
        &play.build_mode.base,
        game::furniture::FurnitureConfig::shared(),
    );
    let points = (score(&input, cfg) + furniture).min(cfg.max_score);

    let tick = play
        .comfort
        .tick(dt, at_camp, resting, points, cfg);
    if tick.buff_started {
        play_state.show_toast(format!(
            "Rested: faster stamina and XP for {:.0} min",
            cfg.buff.minutes
        ));
    }

    let stamina_mult = play.comfort.stamina_regen_mult(cfg);
    // V10 S3: a meal's XP buff stacks with the Rested bonus.
    let xp_mult = play.comfort.xp_mult(cfg) * play_state.nutrition.xp_multiplier() * night_xp_mult
        * crate::profession_play::mods(play_state).xp_mul();
    play_state.camp.skills.set_xp_multiplier(xp_mult);
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.stamina.comfort_regen_multiplier = stamina_mult;
    }
}

/// Every cozy model id within the radius: world props of the loaded chunks, and the
/// player's placed build parts (as "build_<part>").
fn collect_nearby_models(
    at: Vec3,
    cfg: &ComfortConfig,
    library: &PropLibrary,
    world: &WorldState,
    base: &game::building::BaseState,
    out: &mut Vec<String>,
) {
    let radius_sq = cfg.radius_m * cfg.radius_m;
    if let Some(streamer) = world.streamer.as_ref() {
        for chunk in streamer.chunks.values() {
            for placed in &chunk.placed {
                if placed.centre.distance_squared(at) <= radius_sq
                    && let Some(name) = library.model_name(placed.model)
                    && cfg.matches_any(name)
                {
                    out.push(name.to_string());
                }
            }
        }
    }
    for part in base.parts_in_radius(at, cfg.radius_m) {
        let id = format!("build_{}", part.part);
        if cfg.matches_any(&id) {
            out.push(id);
        }
    }
}

/// The save value of the comfort state.
pub fn to_save(state: &ComfortState) -> serde_json::Value {
    state.to_save()
}

/// Restores the comfort state from a save value (a missing key keeps a fresh state).
pub fn from_save(state: &mut ComfortState, value: &serde_json::Value) {
    state.from_save(value);
}
