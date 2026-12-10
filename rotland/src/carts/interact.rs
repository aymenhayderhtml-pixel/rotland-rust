//! The E prompt of the carts: tap grabs or lets go the hand cart and hitches or unhitches the
//! trailer, hold opens their storage. Wired at the end of `frame_world`.

use engine::Input;
use game::carts::CartKind;
use game::storage::StorageTarget;
use glam::Vec2;

use crate::app::state::{ActorsState, PlaySide, UiState};
use crate::storage_hold::HoldEvent;

/// Forgets a half-done hold (the cart left, a screen opened, another prompt took E).
fn reset(actors: &mut ActorsState) {
    if let Some(carts) = actors.carts.as_mut() {
        carts.reset_hold();
    }
}

/// Steps the cart prompt and its E press.
pub fn interact(
    input: &Input,
    dt: f32,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    if ui.screen_open() {
        reset(actors);
        return;
    }
    if actors.riding != game::Riding::None {
        reset(actors);
        return;
    }
    let Some(ppos) = actors.player_ctrl.as_ref().map(|p| p.position) else {
        reset(actors);
        return;
    };
    // Another prompt already owns E this frame.
    if play.play.as_ref().is_some_and(|p| p.has_prompt()) {
        reset(actors);
        return;
    }
    let held = input.held(ui.keys.interact) && !ui.e_used;
    let seconds = crate::storage_hold::hold_seconds();
    let Some((range, hitch_range)) = actors.carts.as_ref().map(|carts| {
        let cfg = carts.config();
        (cfg.interact_range_m, cfg.hitch_range_m)
    }) else {
        return;
    };
    let nearest_car = actors.cars.as_ref().and_then(|cars| {
        cars.live_cars()
            .filter(|c| c.body.position.distance(ppos) <= hitch_range)
            .min_by(|a, b| {
                a.body
                    .position
                    .distance(ppos)
                    .total_cmp(&b.body.position.distance(ppos))
            })
            .map(|c| c.id.clone())
    });
    let Some(carts) = actors.carts.as_mut() else {
        return;
    };
    let Some((id, kind, was_hitched)) = carts
        .carts()
        .nearest(Vec2::new(ppos.x, ppos.z), range)
        .map(|c| (c.id.clone(), c.kind, c.hitched_car.is_some()))
    else {
        carts.reset_hold();
        return;
    };
    let event = carts.step_hold(&id, held, dt, seconds);
    let mut open = None;
    match event {
        HoldEvent::Tap => {
            if let Some(cart) = carts.carts_mut().get_mut(&id) {
                match kind {
                    CartKind::Hand => cart.grabbed = !cart.grabbed,
                    CartKind::Trailer => {
                        cart.hitched_car = if cart.hitched_car.is_some() {
                            None
                        } else {
                            nearest_car.clone()
                        };
                    }
                }
            }
            ui.e_used = true;
        }
        HoldEvent::Open => {
            open = Some(StorageTarget::Cart(id.clone()).key());
            ui.e_used = true;
        }
        HoldEvent::Idle => {}
    }
    let (grabbed, hitched) = carts
        .carts()
        .get(&id)
        .map(|c| (c.grabbed, c.hitched_car.is_some()))
        .unwrap_or((false, was_hitched));
    if let Some(key) = open {
        crate::storage_play::open_screen(key, &mut actors.open_trunk, &mut ui.hub);
        return;
    }
    let prompt = match kind {
        CartKind::Hand if grabbed => "[E] Let go of the cart   [hold E] Open cart",
        CartKind::Hand => "[E] Grab the cart   [hold E] Open cart",
        CartKind::Trailer if hitched => "[E] Unhitch the trailer   [hold E] Open trailer",
        CartKind::Trailer if nearest_car.is_some() => {
            "[E] Hitch the trailer to the car   [hold E] Open trailer"
        }
        CartKind::Trailer => "[hold E] Open trailer",
    };
    if let Some(play_state) = play.play.as_mut() {
        play_state.set_prompt(prompt.to_string());
    }
}
