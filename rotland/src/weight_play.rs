//! Carry weight in the game (V10 S5): the limit from gear and skill, the walk
//! penalty over it, and the numbers for the bag header and the HUD line.
//!
//! The rules live in `game_player::weight`; this file gathers the game state
//! (bag, worn clothing, skill level, meal buff) and applies the result.

use std::sync::OnceLock;

use game::weight::{
    CarryInputs, Encumbrance, WeightConfig, carried_weight, carry_limit, evaluate, gear_bonus_kg,
    gear_quick_slots,
};

use crate::play::PlayState;

/// `data/weight.json`, read once. A broken file falls back to the built-in numbers.
pub fn config() -> &'static WeightConfig {
    static CFG: OnceLock<WeightConfig> = OnceLock::new();
    CFG.get_or_init(|| match WeightConfig::from_repo() {
        Ok(cfg) => cfg,
        Err(e) => {
            log::error!("weight rules use defaults: {e}");
            WeightConfig::default()
        }
    })
}

/// The plain numbers the carry limit needs, gathered from the play state.
fn inputs(play: &PlayState, cfg: &WeightConfig) -> CarryInputs {
    CarryInputs {
        gear_kg: gear_bonus_kg(&play.inventory, &play.clothing, &play.clothing_cfg, cfg),
        quick_slots: gear_quick_slots(&play.inventory, &play.clothing, &play.clothing_cfg, cfg),
        strength_level: play.camp.skills.get_level(&cfg.strength_skill),
        extra_kg: play.nutrition.carry_bonus_kg() + crate::profession_play::mods(play).carry_bonus_kg(),
    }
}

/// The bag weight, the limit, and the speed step the player is in.
pub fn status(play: &PlayState) -> (f32, f32, Encumbrance) {
    let cfg = config();
    let limit = carry_limit(&inputs(play, cfg), cfg);
    // V10 QD: worn armor tiers add their extra kg (data/armor.json weight).
    let total = carried_weight(&play.inventory, &play.items, cfg)
        + game::armor_weight(&play.inventory, &play.armor_cfg);
    (total, limit, evaluate(total, limit, cfg))
}

/// One call from the movement frame: sets the bag's real cap, slows the walk and
/// stops the sprint when the bag is over the carry limit.
pub fn apply(player: &mut game::Player, play: &mut PlayState) {
    let (_, limit, enc) = status(play);
    play.inventory
        .set_max_weight(limit * config().steps.hard_cap_mul);
    player.speed_multiplier *= enc.speed_mul;
    if !enc.can_sprint {
        player.can_sprint = false;
    }
}

/// The small HUD line while heavy; `None` under the limit.
pub fn hud_info(play: &PlayState) -> Option<rotland_ui::hud::WeightHudInfo> {
    let (total, limit, enc) = status(play);
    enc.level
        .is_heavy()
        .then(|| rotland_ui::hud::WeightHudInfo::new(total, limit, enc.level.index()))
}

/// The bag header numbers: total weight, carry limit and quick pouch slots.
pub fn carry_view(play: &PlayState) -> rotland_ui::hub_ui::CarryView {
    let cfg = config();
    let inputs = inputs(play, cfg);
    let limit = carry_limit(&inputs, cfg);
    let total = status(play).0;
    rotland_ui::hub_ui::CarryView {
        total_kg: total,
        limit_kg: limit,
        quick_slots: inputs.quick_slots,
    }
}
