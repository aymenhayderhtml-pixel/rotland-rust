//! `pose`: what the player is doing now, the item in hand, and how far each hand is from where it
//! should be (cm). The hand positions come from the animator's last pose (`hand_report`).

use super::commands::Ctx;

/// The activity (bike, horse, car, boat, on foot), the item in hand, and each hand's distance to its goal.
pub fn pose(ctx: &mut Ctx) -> String {
    let activity = if ctx.actors.riding.bike_id().is_some() {
        "bike"
    } else if ctx.actors.riding.horse_id().is_some() {
        "horse"
    } else if matches!(ctx.actors.riding, game::Riding::Car(_)) {
        "car"
    } else if matches!(ctx.actors.riding, game::Riding::Boat(_)) {
        "boat"
    } else if ctx.actors.carts.as_ref().is_some_and(|c| c.carts().hand_grabbed()) {
        "cart"
    } else {
        "on foot"
    };
    let hand = ctx
        .play
        .play
        .as_ref()
        .and_then(|ps| ps.hotbar.equipped_item_id())
        .unwrap_or("empty");
    let report = ctx
        .actors
        .player_visual
        .as_ref()
        .map_or([None, None], |v| v.animator.hand_report());
    // A hand with no goal (no bike, horse or weapon) shows `-`
    let cm = |h: Option<(glam::Vec3, glam::Vec3)>| {
        h.map_or("-".to_string(), |(actual, goal)| format!("{:.1}", actual.distance(goal) * 100.0))
    };
    // Each hand relative to the chest joint, metres (a hand inside the body shows near 0 0 0)
    let rel = ctx
        .actors
        .player_visual
        .as_ref()
        .and_then(|v| v.animator.hand_rel_chest())
        .map_or("-".to_string(), |[l, r]| {
            format!("Lrel {:.2} {:.2} {:.2} Rrel {:.2} {:.2} {:.2}", l.x, l.y, l.z, r.x, r.y, r.z)
        });
    format!("OK pose {activity} hand {hand} L {} cm R {} cm {rel}", cm(report[0]), cm(report[1]))
}
