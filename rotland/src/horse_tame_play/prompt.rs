//! Horse prompts, E-key choice and short messages (R51-06b). Pure functions, so the rules and the
//! wording can be tested without a window.

use game::horses::{HorseConfig, HorseMode, WildTameState};
use game::items::Inventory;
use glam::Vec3;

use super::{nearest_wild};
use crate::horse_view::HorseSim;

/// What the trust bar shows: the wild horse the player is near, with its trust and feeds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrustBar {
    pub trust: f32,
    pub feeds: u32,
    pub feeds_needed: u32,
}

/// The trust bar for the nearest wild horse with taming progress within `hudShowRangeM`. No bar once
/// a horse is tamed.
pub fn trust_bar(sim: &HorseSim, player: Vec3) -> Option<TrustBar> {
    if sim.tamed.is_some() {
        return None;
    }
    let (id, _) = nearest_wild(sim, player, sim.config.hud_show_range_m)?;
    let state = sim.tame.states.get(&id)?;
    Some(TrustBar { trust: state.trust, feeds: state.feeds, feeds_needed: sim.config.feeds_needed })
}

/// The horse's health as a prompt line (R53-09), rounded: "Horse health: 45/100".
pub fn health_line(hp: f32, max: f32) -> String {
    format!("Horse health: {}/{}", hp.round() as i32, max.round() as i32)
}

/// The health text for the HUD strip and far prompts: the health line, or "Your horse is dead".
pub fn health_text(sim: &HorseSim) -> String {
    if sim.danger.is_dead() {
        "Your horse is dead".to_string()
    } else {
        health_line(sim.danger.hp, sim.danger.max)
    }
}

/// A prompt with the health line under it. A dead horse's prompt already says so, so it stays as is.
#[allow(dead_code)] // F3-HUD: no prompt uses it now (health is on the bottom-left strip)
pub fn with_health(prompt: String, sim: &HorseSim) -> String {
    if sim.danger.is_dead() {
        prompt
    } else {
        format!("{prompt}\n{}", health_line(sim.danger.hp, sim.danger.max))
    }
}

/// Which horse, if any, the E key is for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseSlot {
    /// No horse prompt (another prompt is showing, E was used, or no horse is near).
    None,
    /// The tamed horse is near: E switches Follow / Stay.
    Tamed,
    /// A wild horse is near and the player has no horse yet: E feeds it.
    Wild,
    /// A wild horse is near but the player already has one: nothing to do.
    AlreadyHorse,
}

/// Horses come LAST in the E order: only when nothing else is showing and E is still unused.
/// `busy` is true while E belongs to something else this frame: a pickup, build mode (its door), a
/// ladder or a rope (R51-06b point 8).
pub fn horse_slot(near_tamed: bool, near_wild: bool, tamed_exists: bool, other_prompt: bool, e_used: bool, busy: bool) -> HorseSlot {
    if other_prompt || e_used || busy {
        HorseSlot::None
    } else if near_tamed {
        HorseSlot::Tamed
    } else if near_wild && tamed_exists {
        HorseSlot::AlreadyHorse
    } else if near_wild {
        HorseSlot::Wild
    } else {
        HorseSlot::None
    }
}

/// The food the horse eats first from the bag (`foodItems` order), if the bag has any.
pub fn first_food(bag: &Inventory, cfg: &HorseConfig) -> Option<String> {
    cfg.food_items.iter().find(|id| bag.has(id, 1)).cloned()
}

/// "apple" -> "Apple".
pub fn food_label(item: &str) -> String {
    let mut chars = item.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The prompt for a wild horse in feed range (the reason it can't eat is shown instead of "[E]").
pub fn wild_prompt(state: &WildTameState, food: Option<&str>, feeds_needed: u32) -> String {
    if state.spooked {
        return "Too scared, give it time".to_string();
    }
    if state.eat_timer > 0.0 {
        return "Eating...".to_string();
    }
    if state.feed_cooldown > 0.0 {
        return "Still chewing, wait a moment".to_string();
    }
    let Some(food) = food else {
        return "Needs an apple, carrot or wheat".to_string();
    };
    if state.feeds >= feeds_needed && state.trust < 100.0 {
        return "Stay calm nearby to win its trust".to_string();
    }
    format!("[E] Feed horse ({})", food_label(food))
}

/// The prompt for the tamed horse in reach: the action E does now.
pub fn tamed_prompt(mode: HorseMode) -> &'static str {
    match mode {
        HorseMode::Follow => "[E] Horse: stay here",
        HorseMode::Stay => "[E] Horse: follow me",
    }
}

/// The short message after E switches the tamed horse's mode.
pub fn tamed_toggle_toast(mode: HorseMode) -> &'static str {
    match mode {
        HorseMode::Follow => "The horse will follow you",
        HorseMode::Stay => "The horse will stay here",
    }
}

/// The message after a horse ate: the feeds so far out of the feeds needed.
pub fn feed_toast(item: &str, feeds: u32, feeds_needed: u32) -> String {
    format!("The horse ate the {item}. Feeds {feeds} of {feeds_needed}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horse_tame_prompt_wild_wording_follows_the_state() {
        let mut st = WildTameState::default();
        assert_eq!(wild_prompt(&st, Some("apple"), 3), "[E] Feed horse (Apple)");
        assert_eq!(wild_prompt(&st, None, 3), "Needs an apple, carrot or wheat");
        st.eat_timer = 2.0;
        assert_eq!(wild_prompt(&st, Some("apple"), 3), "Eating...");
        st.eat_timer = 0.0;
        st.feed_cooldown = 5.0;
        assert_eq!(wild_prompt(&st, Some("apple"), 3), "Still chewing, wait a moment");
        st.feed_cooldown = 0.0;
        st.spooked = true;
        assert_eq!(wild_prompt(&st, Some("apple"), 3), "Too scared, give it time");
        st.spooked = false;
        st.feeds = 3;
        st.trust = 80.0;
        assert_eq!(wild_prompt(&st, Some("apple"), 3), "Stay calm nearby to win its trust");
    }

    #[test]
    fn horse_tame_prompt_tamed_wording_names_the_next_action() {
        assert_eq!(tamed_prompt(HorseMode::Follow), "[E] Horse: stay here");
        assert_eq!(tamed_prompt(HorseMode::Stay), "[E] Horse: follow me");
        assert_eq!(food_label("wheat"), "Wheat");
        assert_eq!(feed_toast("apple", 2, 3), "The horse ate the apple. Feeds 2 of 3");
    }

    #[test]
    fn horse_tame_prompt_e_goes_last_and_only_once() {
        // Nothing else showing: a near tamed horse toggles, a near wild one is fed
        assert_eq!(horse_slot(true, false, true, false, false, false), HorseSlot::Tamed);
        assert_eq!(horse_slot(false, true, false, false, false, false), HorseSlot::Wild);
        // The player already has a horse: a wild one is only "already"
        assert_eq!(horse_slot(false, true, true, false, false, false), HorseSlot::AlreadyHorse);
        // Another prompt showing (NPC, car, boat, corpse, fire, loot, door, crate, dog): no horse prompt
        assert_eq!(horse_slot(true, true, true, true, false, false), HorseSlot::None);
        // Busy with another E action (pickup, build mode door, ladder): the horse waits
        assert_eq!(horse_slot(false, true, false, false, false, true), HorseSlot::None);
        // E already used this frame by something else: one press never does two things
        assert_eq!(horse_slot(false, true, false, false, true, false), HorseSlot::None);
        assert_eq!(horse_slot(false, false, false, false, false, false), HorseSlot::None);
    }

    #[test]
    fn horse_health_line_rounds_and_is_kept_under_the_prompt() {
        assert_eq!(health_line(45.4, 100.0), "Horse health: 45/100");
        assert_eq!(health_line(44.6, 100.0), "Horse health: 45/100");
        let mut sim = HorseSim::new(HorseConfig::default(), game::horse_herds::HerdStepConfig::default());
        sim.danger.hp = 45.0;
        sim.danger.max = 100.0;
        assert_eq!(with_health("[E] Horse: stay here".to_string(), &sim), "[E] Horse: stay here\nHorse health: 45/100");
        assert_eq!(health_text(&sim), "Horse health: 45/100");
        sim.danger.mood = game::horses::danger::HorseMood::Dead;
        assert_eq!(health_text(&sim), "Your horse is dead");
        assert_eq!(with_health("Your horse is dead".to_string(), &sim), "Your horse is dead");
    }

    #[test]
    fn horse_tame_prompt_first_food_follows_the_list_order() {
        let cfg = HorseConfig::default();
        let mut bag = Inventory::new();
        assert_eq!(first_food(&bag, &cfg), None);
        bag.add("wheat", 2);
        assert_eq!(first_food(&bag, &cfg).as_deref(), Some("wheat"));
        bag.add("apple", 1);
        assert_eq!(first_food(&bag, &cfg).as_deref(), Some("apple"), "apple is first in foodItems");
    }
}
