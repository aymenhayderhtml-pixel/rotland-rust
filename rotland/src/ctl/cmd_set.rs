//! `set player.health <0..max>` and `set world.time <0..24>`. Health goes down through the same
//! damage path as a real hit, so 0 knocks the player down (or kills) the same way.

use super::cmd_world::time;
use super::commands::Ctx;

/// Sets the player's health, clamped to 0..max. Lowering it is a hit; raising it heals.
pub fn player_health(ctx: &mut Ctx, value: f32) -> String {
    let now = ctx.actors.downed.last_play_time();
    let Some(combat) = ctx.actors.combat.as_mut() else {
        return "ERR player health not loaded yet".to_string();
    };
    let target = value.clamp(0.0, combat.health.max());
    let current = combat.health.current();
    if target < current {
        combat.take_damage_with_downed(&[current - target], &mut ctx.actors.downed.machine, now, false);
    } else {
        combat.health.heal(target - current);
    }
    let hp = ctx.actors.combat.as_ref().map_or(target, |c| c.health.current());
    format!("OK player.health {hp:.0}")
}

/// Sets the hour of day, the same as `time`.
pub fn world_time(ctx: &mut Ctx, hour: f32) -> String {
    time(ctx, hour)
}
