//! Riding a raft or skiff (V6-WIRE). E at a raft in reach gets on; the move keys steer; E gets off.
//! A parked raft also opens its hold on a held E (like the boat hold). The raft carries the player:
//! the player's x/z follow the raft every frame and the water code treats them as seated.

use engine::Input;
use game::storage::StorageTarget;
use game_player::Riding;
use game_player::rafts::RaftControls;
use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::app::state::{ActorsState, UiState};
use crate::rafts::RaftWorld;
use crate::storage_hold::{self, HoldEvent};
use crate::storage_play;

/// The raft closest to the player that is within its get-in range, if any.
pub fn nearest_in_reach(rafts: &RaftWorld, xz: Vec2) -> Option<String> {
    rafts
        .rafts
        .iter()
        .filter_map(|r| {
            let d = r.pos.distance(xz);
            (d <= r.kind.tuning(&rafts.cfg).get_in_range_m).then(|| (d, r.id.clone()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// The E prompt for rafts: get on one in reach, or get off the one ridden. A parked raft shows the
/// hold too: a tap boards, a held E opens the raft hold. Call only when no other prompt is up and
/// the player is not in a car.
#[allow(clippy::too_many_arguments)]
pub fn raft_enter_prompt(
    input: &Input,
    dt: f32,
    ui: &mut UiState,
    actors: &mut ActorsState,
    ppos: Vec3,
    pressed: bool,
    car_prompt: &mut Option<String>,
) {
    if let Some(id) = actors.riding.raft_id().map(str::to_string) {
        *car_prompt = Some("[E] Get off raft".to_string());
        if pressed {
            // Put the player on the water side of the raft, a little off its hull
            if let Some(p) = actors.rafts.pos_of(&id) {
                actors.player.x = p.x + 2.5;
                actors.player.z = p.y;
                if let Some(ctrl) = actors.player_ctrl.as_mut() {
                    ctrl.position.x = actors.player.x;
                    ctrl.position.z = actors.player.z;
                    ctrl.velocity = Vec3::ZERO;
                }
            }
            actors.riding = Riding::None;
            actors.rafts.e_hold.reset();
            *car_prompt = None;
        }
        return;
    }
    let xz = Vec2::new(ppos.x, ppos.z);
    let Some(id) = nearest_in_reach(&actors.rafts, xz) else {
        actors.rafts.e_hold.reset();
        return;
    };
    let parked = actors.rafts.is_parked(&id);
    let event = if parked && !ui.screen_open() {
        actors
            .rafts
            .e_hold
            .step(input.held(ui.keys.interact), dt, storage_hold::hold_seconds())
    } else {
        actors.rafts.e_hold.reset();
        HoldEvent::Idle
    };
    if event == HoldEvent::Open {
        storage_play::open_screen(
            StorageTarget::Raft(id.clone()).key(),
            &mut actors.open_trunk,
            &mut ui.hub,
        );
        ui.e_used = true;
    }
    *car_prompt = Some(if parked {
        "[E] Get on raft   [hold E] Raft hold".to_string()
    } else {
        "[E] Get on raft".to_string()
    });
    let enter = if parked { event == HoldEvent::Tap } else { pressed };
    if enter {
        actors.riding = Riding::Raft(id);
        actors.rafts.e_hold.reset();
        *car_prompt = None;
    }
}

/// Steps the raft the player rides with the move keys and carries the player along.
/// Returns true while the player rides a raft (the caller then skips the boat steps).
pub fn step_raft_rider(actors: &mut ActorsState, lake: Option<&LakeLayout>, move_vec: Vec2, dt: f32) -> bool {
    let Some(id) = actors.riding.raft_id().map(str::to_string) else {
        return false;
    };
    let Some(lake) = lake else {
        return true;
    };
    // Same keys as the rower: forward is up, turn follows the x axis
    let controls = RaftControls { throttle: -move_vec.y, turn: move_vec.x };
    let is_water = |p: Vec2| lake.depth_at(p) > 0.5;
    if actors.rafts.drive(&id, controls, dt, &is_water).is_none() {
        // The raft is gone (a bad save): get off
        actors.riding = Riding::None;
        return false;
    }
    if let Some(p) = actors.rafts.pos_of(&id) {
        // Sit on the deck: the real player position follows the raft (like the boat seat).
        let y = actors.rafts.deck_y(&id, lake.water_level).unwrap_or(actors.player.y);
        actors.player = Vec3::new(p.x, y, p.y);
        if let Some(ctrl) = actors.player_ctrl.as_mut() {
            ctrl.position = Vec3::new(p.x, y, p.y);
            ctrl.velocity = Vec3::ZERO;
        }
    }
    true
}
