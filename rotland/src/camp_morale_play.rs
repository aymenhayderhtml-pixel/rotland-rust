//! V10 N3: camp member morale. Each frame it syncs the roster, applies job speed and runs
//! the dawn night report through the camp director (game::morale, see morale/link.rs).
//! V10 P3 RG adds downed members in a breached night attack and their countdown.

use game::journal::JournalCategory;

use crate::app::state::{ActorsState, PlaySide};

/// Runs once per frame while a camp exists.
pub fn update(dt: f32, play: &mut PlaySide, actors: &mut ActorsState) {
    let day = play.clock.day;
    let hour = play.hour;
    let Some(npcs) = actors.camp_npcs.as_mut() else {
        return;
    };
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let beds = npcs.director.residents().len() as u32;
    let comfort = play_state.camp.upgrades.walls_level > 0;
    let attacked = play_state.camp.nights.attack_active();
    npcs.director.morale_note_attack(attacked);
    let food_kinds = food_kinds(play_state);
    let hungry = play_state.hunger.is_low();
    npcs.director.morale_tick(day, hour, beds, comfort, food_kinds, hungry);

    // V10 P3 RG: once the yard is breached, members are downed one at a time; the player can
    // help them up (E) before the countdown runs out.
    let breached = attacked && !play_state.camp.nights.camp_safe();
    if let Some(id) = npcs.director.morale_down_frame(dt, breached) {
        play_state.show_toast(format!("{id} is down! Press E near them to help"));
        let _ = play_state.journal.unlock(JournalCategory::Notes, "camp_member_downed");
    }
    let died = npcs.director.morale_tick_downed(dt);
    if !died.is_empty() {
        npcs.director.morale_hide_dead(&died);
        for id in &died {
            play_state.show_toast(format!("{id} died of their wounds"));
        }
        let _ = play_state.journal.unlock(JournalCategory::Notes, "camp_member_died");
    }
}

/// Different food kinds in the camp bank (QF): the food variety the members eat.
fn food_kinds(play_state: &crate::play::PlayState) -> u32 {
    let bank = play_state.camp.bank.items();
    let mut kinds: Vec<&str> = Vec::new();
    for stack in bank.slots().iter().flatten() {
        let is_food = bank.registry().get(&stack.item_id).is_some_and(|d| d.category == game::items::ItemCategory::Food);
        if is_food && !kinds.contains(&stack.item_id.as_str()) {
            kinds.push(&stack.item_id);
        }
    }
    kinds.len() as u32
}
