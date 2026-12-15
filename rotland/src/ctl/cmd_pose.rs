//! `pose`: what the player is doing now and where the hands should be. The hand-bone distances
//! are not read yet (the skeleton's hand world position is not exposed), so this reports the state only.

use super::commands::Ctx;

/// The activity (bike, horse, car, boat, on foot) and the weapon or tool in hand.
pub fn pose(ctx: &mut Ctx) -> String {
    let activity = if ctx.actors.riding.bike_id().is_some() {
        "bike"
    } else if ctx.actors.riding.horse_id().is_some() {
        "horse"
    } else if matches!(ctx.actors.riding, game::Riding::Car(_)) {
        "car"
    } else if matches!(ctx.actors.riding, game::Riding::Boat(_)) {
        "boat"
    } else {
        "on foot"
    };
    let hand = ctx
        .play
        .play
        .as_ref()
        .and_then(|ps| ps.hotbar.equipped_item_id())
        .unwrap_or("empty");
    format!("OK pose {activity}, hand {hand}, hand bone distances: not read yet")
}
