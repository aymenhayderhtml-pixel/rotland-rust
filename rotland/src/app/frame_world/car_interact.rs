//! Car prompts for one frame: drive a car in reach, pour fuel, repair a wreck, or open a parked car's trunk.

use engine::Input;
use winit::keyboard::KeyCode;

use super::super::state::{ActorsState, PlaySide, RenderState, UiState};
use super::focus::Focus;
use crate::storage_hold::{self, HoldEvent};
use crate::{boat_ride, boat_world::motor_repair_ui as boat_repair, hub_ui, storage_play, trunk_play};
use game::boats::hold::can_open_hold;
use game::boats::{BoatKind, MOTOR_BOAT_ID};
use game::storage::StorageTarget;

mod prompts;

use self::prompts::{boat_enter_prompt, car_and_trunk_prompt, motor_boat_prompt};

/// The car prompt (and the distance to it) for this frame; leaves the NPC unset when a car prompt shows.
pub(super) fn car_block(
    input: &Input,
    dt: f32,
    render: &RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
    audio: &mut Option<audio::Audio>,
    focus: &mut Focus,
    lake: Option<&world::LakeLayout>,
) {
    let ppos = focus.ppos;
    let facing = focus.facing;
    let pressed = focus.pressed;
    let npc = focus.npc.take();
    let shopkeeper = focus.shopkeeper.take();
    if let Some(play_state) = play.play.as_mut() {
        let (mut car_prompt, mut car_dist) = car_and_trunk_prompt(
            input,
            render,
            play_state,
            actors,
            ui,
            audio,
            ppos,
            facing,
            pressed,
            npc.is_none(),
            shopkeeper.is_none(),
        );
        let (motor_prompt, motor_used_e) = motor_boat_prompt(
            input,
            ppos,
            lake,
            actors,
            play_state,
            npc.is_none(),
            pressed,
            &mut car_prompt,
            &mut car_dist,
        );
        // V6: get on or off a raft or skiff with E (before the boat prompt, which waits for no prompt)
        if car_prompt.is_none() && npc.is_none() && actors.riding.car_id().is_none() {
            crate::rafts::ride::raft_enter_prompt(input, dt, ui, actors, ppos, pressed, &mut car_prompt);
        }
        let boat_hold_active = boat_enter_prompt(
            input,
            dt,
            ppos,
            pressed,
            lake,
            actors,
            play_state,
            ui,
            npc.is_none(),
            motor_prompt,
            motor_used_e,
            &mut car_prompt,
            &mut car_dist,
        );
        // No hold of E at the motor boat this frame: the timer starts over (R61-13)
        if !boat_hold_active && let Some(bw) = actors.boats.as_mut() {
            bw.e_hold.reset();
        }
        let npc = if car_prompt.is_some() { None } else { npc };
        focus.car_prompt = car_prompt;
        focus.car_dist = car_dist;
        focus.npc = npc;
        focus.shopkeeper = shopkeeper;
    }
}
