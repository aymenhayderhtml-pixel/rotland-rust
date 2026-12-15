//! Prompt state shared by the interaction steps of one frame, and the setup that finds what the
//! player faces (crates in reach, the camp person in front, the shopkeeper).

use engine::Input;
use glam::Vec3;
use winit::keyboard::KeyCode;

use super::super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};

/// What the player is facing this frame, and the prompts found so far (threaded through the steps).
#[derive(Default)]
pub(super) struct Focus {
    pub ppos: Vec3,
    pub facing: Vec3,
    pub pressed: bool,
    /// Shift is held (the safehouse takes a board off with Shift+E).
    pub shift: bool,
    pub interact_range: f32,
    pub npc: Option<(String, String, String)>,
    pub shopkeeper: Option<(String, Vec3, f32)>,
    pub car_prompt: Option<String>,
    pub car_dist: f32,
    pub corpse_prompt: Option<String>,
    pub corpse_dist: f32,
    pub other_dist: f32,
    pub free: bool,
    pub rescue_free: bool,
}

/// Finds the crates in reach, the NPC or shopkeeper in front, and whether E was pressed.
pub(super) fn read_focus(
    input: &Input,
    ui: &UiState,
    session: &SessionState,
    play: &mut PlaySide,
    actors: &ActorsState,
    world: &mut WorldState,
) -> Focus {
    let mut focus = Focus::default();
    if let (Some(play_state), Some(p)) = (play.play.as_mut(), actors.player_ctrl.as_ref()) {
        // Crates within reach: only the nearby chunks' spots are looked at
        let facing = game::yaw_forward(p.yaw);
        world.near_crates_scratch.clear();
        if let Some(st) = world.streamer.as_ref() {
            for c in st.chunks.values() {
                for spot in &c.crates {
                    if spot.position.distance_squared(p.position) < 25.0 {
                        world.near_crates_scratch.push(spot.clone());
                    }
                }
            }
        }
        // V10 W4A: the hospital's own loot containers (drawn by the hospital props).
        if let Some(hospital) = world.hospital.as_ref() {
            world.near_crates_scratch.extend(hospital.crates_near(p.position, 25.0));
        }
        // V10 W4B: the bunker's own loot containers (armory, storage, pharmacy, vault).
        if let Some(bunker) = world.bunker.as_ref() {
            world.near_crates_scratch.extend(bunker.near_crates(p.position, 5.0));
        }
        // V10 W5 W4C: the sewers' own loot containers (junctions, pump room, deep tunnel).
        if let Some(sewers) = world.sewers.as_ref() {
            world.near_crates_scratch.extend(sewers.near_crates(p.position, 5.0));
        }
        // V10 W6 W4D: the mall's own loot containers (drawn by the mall props).
        if let Some(mall) = world.mall.as_ref() {
            world.near_crates_scratch.extend(mall.crates_near(p.position, 25.0));
        }
        // V10 P3 RB: the unread story notes, as interactable spots.
        world.near_crates_scratch.extend(play_state.main_quest.near_spots(p.position, 25.0));
        world
            .near_crates_scratch
            .retain(|s| play.metro_radio.can_open_crate(&s.crate_id));
        // E talks to the camp person in front (trader, banker, bounty board) before crates and items
        let npc = actors
            .camp_npcs
            .as_ref()
            .and_then(|c| c.facing(p.position, facing));
        let interact_range = play_state.camp.gunsmith_config.interact_range;
        let shopkeeper = actors
            .gunsmith_world
            .facing_shopkeeper(p.position, facing, interact_range)
            .map(|(k, d)| (k.town_key.clone(), k.position, d));
        // --hold-e (dev) is one press per run, like a real key press (R44 fix)
        let hold_press = session.test_flags.hold_e
            && !play.safe_house.test_press_spent
            && session.play_time >= crate::safe_house_play::TEST_ACTION_DELAY_S;
        if hold_press {
            play.safe_house.test_press_spent = true;
        }
        let pressed = (input.pressed(ui.keys.interact) || hold_press)
            && !ui.screen_open()
            && !ui.e_used
            && !play_state.main_quest.panel_open();
        play_state.camp.player_at = p.position;
        focus.ppos = p.position;
        focus.facing = facing;
        focus.npc = npc;
        focus.shopkeeper = shopkeeper;
        focus.interact_range = interact_range;
        focus.pressed = pressed;
        focus.shift = input.held(KeyCode::ShiftLeft) || input.held(KeyCode::ShiftRight);
    }
    focus
}
