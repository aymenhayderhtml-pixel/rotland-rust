//! Read-only commands: `state`, `log`, `cam`.

use glam::Vec3;

use super::cmd_world::nearest_territory;
use super::commands::Ctx;
use super::log_tail;

/// Player position, facing, health, hour, weapon in hand, nearest territory.
pub fn state(ctx: &Ctx) -> String {
    let p = ctx.actors.player;
    let yaw = ctx.actors.player_ctrl.as_ref().map_or(0.0, |c| c.yaw);
    let hp = ctx
        .actors
        .combat
        .as_ref()
        .map_or("-".to_string(), |c| format!("{:.0}/{:.0}", c.health.current(), c.health.max()));
    let hour = world::time::Clock::format_clock(ctx.play.hour);
    let weapon = ctx
        .play
        .play
        .as_ref()
        .and_then(|ps| ps.hotbar.equipped_item_id())
        .unwrap_or("none");
    let territory = nearest_territory(p).unwrap_or_else(|| "-".to_string());
    format!(
        "OK pos {:.1} {:.1} {:.1} yaw {:.2} hp {hp} hour {hour} weapon {weapon} territory {territory}",
        p.x, p.y, p.z, yaw
    )
}

/// The last `n` WARN and ERROR lines of the game log.
pub fn log(n: usize) -> String {
    let lines = log_tail(n);
    if lines.is_empty() {
        return "OK no events, WARN or ERROR lines".to_string();
    }
    format!("OK {} line(s)\n{}", lines.len(), lines.join("\n"))
}

/// The camera: distance and height from the player, pitch, yaw (degrees), field of view.
pub fn cam(ctx: &Ctx) -> String {
    let c = &ctx.render.camera;
    let p: Vec3 = ctx.actors.player;
    let flat = Vec3::new(c.position.x - p.x, 0.0, c.position.z - p.z).length();
    format!(
        "OK cam dist {flat:.1} m height {:.1} m pitch {:.0} deg yaw {:.0} deg fov {:.0} deg target player",
        c.position.y - p.y,
        c.pitch.to_degrees(),
        c.yaw.to_degrees(),
        c.fov_y_deg
    )
}
