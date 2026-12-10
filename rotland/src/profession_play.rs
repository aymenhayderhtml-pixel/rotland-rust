//! Applies the new game setup (V10 P2): the profession kit and skill boost, the
//! sandbox options and the saved `profession` choice. The rules live in
//! `game_player::professions`; this file only wires them into a fresh world.

use std::sync::OnceLock;

use game::professions::{
    ProfessionState, ProfessionsData, Sandbox, TraitMods, TraitsData, start_plan,
};

use crate::app::state::{PlaySide, SessionState};
use crate::play::PlayState;

/// `data/traits.json`, read once. A broken file gives no trait effects.
fn traits() -> &'static TraitsData {
    static TRAITS: OnceLock<TraitsData> = OnceLock::new();
    TRAITS.get_or_init(|| TraitsData::from_repo().unwrap_or_default())
}

/// The picked traits' numbers for this world. Read on demand from the saved setup,
/// so it is right at world start and after a load alike.
pub fn mods(play: &PlayState) -> TraitMods {
    TraitMods::from_setup(play.camp.profession.setup(), traits())
}

/// Applies the setup picked on the new game screen, once, right after the play state exists.
pub fn apply_new_game(play: &mut PlaySide, session: &mut SessionState) {
    let Some(setup) = session.new_game_setup.take() else {
        return;
    };
    let data = match ProfessionsData::from_repo() {
        Ok(d) => d,
        Err(e) => {
            log::warn!("professions: {e}");
            return;
        }
    };
    let plan = match start_plan(&data, traits(), &setup) {
        Ok(p) => p,
        Err(e) => {
            log::warn!("new game setup: {e}");
            return;
        }
    };
    let sandbox = setup.sandbox.clamped();
    apply_sandbox_clock(&mut play.clock, &mut play.seasons, &sandbox);

    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    for (id, count) in &plan.kit {
        play_state.inventory.add(id, *count);
    }
    // The hotbar was built from the old bag: rebuild it so the kit is reachable on the number keys.
    play_state.hotbar = game::items::Hotbar::new_game(&play_state.inventory);
    play_state.camp.wallet.add(plan.dollars);
    for (skill, xp) in &plan.skill_xp {
        play_state.camp.skills.add_xp(skill, *xp);
    }
    let config = play_state.camp.difficulty_config.clone();
    apply_sandbox_difficulty(&mut play_state.camp.difficulty, &config, &sandbox);
    // The loot multiplier of the sandbox reaches the crate rolls.
    let picked = TraitMods::from_setup(Some(&setup), traits());
    let loot = play_state.camp.difficulty.loot_amount * picked.loot_mul();
    play_state.set_loot_multiplier(loot);
    play_state.camp.profession = ProfessionState::from_setup(setup);
}

/// The sandbox day length and starting season (the season follows the clock day).
fn apply_sandbox_clock(
    clock: &mut world::time::Clock,
    seasons: &mut world::seasons::SeasonsState,
    sandbox: &Sandbox,
) {
    clock.minutes_per_game_hour = sandbox.day_length_min;
    let days = world::seasons::SeasonsData::load()
        .map(|d| d.days_per_season())
        .unwrap_or(7); // data: seasons.json days_per_season
    let index = world::seasons::Season::ALL
        .iter()
        .position(|s| s.key() == sandbox.season.as_str())
        .unwrap_or(0);
    clock.day = index as i32 * days as i32 + 1;
    seasons.update(clock.day, clock.hour);
}

/// The sandbox sliders on top of the difficulty preset.
fn apply_sandbox_difficulty(
    difficulty: &mut game::DifficultySettings,
    config: &game::DifficultyConfigData,
    sandbox: &Sandbox,
) {
    if let Some(preset) = config.preset(&sandbox.difficulty) {
        let mut d = game::DifficultySettings::from_preset(preset, config);
        d.zombie_amount = (d.zombie_amount * sandbox.zombie_amount)
            .clamp(config.min_multiplier, config.max_multiplier);
        d.loot_amount = (d.loot_amount * sandbox.loot_amount)
            .clamp(config.min_multiplier, config.max_multiplier);
        *difficulty = d;
    }
}

/// Re-applies the sandbox day length after a load. The clock day, season and
/// difficulty already come from the save itself.
pub fn apply_loaded_sandbox(play: &mut PlaySide) {
    if let Some(p) = play.play.as_mut() {
        let loot = p.camp.difficulty.loot_amount * mods(p).loot_mul();
        p.set_loot_multiplier(loot);
    }
    let day_length = play
        .play
        .as_ref()
        .and_then(|p| p.camp.profession.setup())
        .map(|s| s.sandbox.clamped().day_length_min);
    if let Some(minutes) = day_length {
        play.clock.minutes_per_game_hour = minutes;
    }
}
