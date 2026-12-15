//! Boss abilities in the world (V10 RA): charge, stomp, scream (call zombies), heal and burrow.
//! `game_zombie::bosses` decides when an ability fires; this file makes it happen to the real
//! zombie, the nearby zombies and the player.

use game::bosses::BossAction;
use glam::{Vec2, Vec3};

use crate::bosses::BossRuntime;
use crate::combat::Combat;
use crate::downed_play::DownedPlay;
use crate::zombies::Zombies;

/// Metres from the player at which a charge lands its hit.
const CHARGE_REACH_M: f32 = 1.5; // new: DECISIONS 2026-12-11 (charge reach)
/// How fast a burrowed boss sinks out of sight (m/s).
const BURROW_SINK_MPS: f32 = 20.0; // new: DECISIONS 2026-12-11 (burrow)
/// How far from the player a burrowed boss comes back up (m).
const REAPPEAR_M: f32 = 2.5; // new: DECISIONS 2026-12-11 (burrow)

/// An ability that plays out over several frames.
#[derive(Clone, Copy, Debug)]
pub enum Running {
    /// Dash at the player; `damage` lands once when it arrives.
    Charge { speed: f32, damage: f32 },
    /// Under the ground for `left` seconds, then it comes up near the player.
    Burrow { left: f32 },
}

/// Where one charge step takes the boss: the new position and whether it reached the player.
pub fn charge_step(pos: Vec3, player: Vec3, speed: f32, dt: f32) -> (Vec3, bool) {
    let to = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z);
    let dist = to.length();
    if dist <= 1e-3 {
        return (pos, true);
    }
    let step = (speed * dt).min(dist);
    (pos + to / dist * step, dist - step <= CHARGE_REACH_M)
}

impl BossRuntime {
    /// Advances every spawned boss's abilities for this frame: fires the ones the phase allows,
    /// then runs the charge/burrow that are in progress. `combat`/`downed` take the player damage
    /// through the normal knocked-down path.
    #[allow(clippy::too_many_arguments)]
    pub fn tick_abilities(
        &mut self,
        z: &mut Zombies,
        mut combat: Option<&mut Combat>,
        downed: &mut DownedPlay,
        now: f64,
        player: Vec3,
        dt: f32,
    ) {
        let ids: Vec<(String, u64)> =
            self.zombie_ids.iter().map(|(b, zid)| (b.clone(), *zid)).collect();
        for (bid, zid) in ids {
            let Some(def) = self.cfg.by_id(&bid).cloned() else { continue };
            let Some((pos, dead)) = z
                .list
                .iter()
                .find(|q| q.id == zid)
                .map(|q| (q.position, q.health.is_dead()))
            else {
                continue;
            };
            if dead {
                continue;
            }
            let dist = Vec2::new(pos.x - player.x, pos.z - player.z).length();
            let actions = match self.states.get_mut(&bid) {
                Some(state) => state.tick(&def, dt, dist),
                None => Vec::new(),
            };
            for action in actions {
                match action {
                    BossAction::Charge { speed, damage } => {
                        self.running.insert(bid.clone(), Running::Charge { speed, damage });
                    }
                    BossAction::Stomp { radius, damage } => {
                        if dist <= radius {
                            hurt(&mut combat, downed, now, damage);
                        }
                    }
                    BossAction::CallZombies { count, radius } => {
                        call_zombies(z, zid, pos, count, radius);
                    }
                    BossAction::Heal { radius, amount } => heal_near(z, pos, radius, amount),
                    BossAction::Burrow { seconds } => {
                        self.running.insert(bid.clone(), Running::Burrow { left: seconds });
                    }
                }
            }
            self.run_running(z, &bid, zid, &mut combat, downed, now, player, dt);
        }
    }

    /// Plays out the running charge or burrow of one boss.
    #[allow(clippy::too_many_arguments)]
    fn run_running(
        &mut self,
        z: &mut Zombies,
        bid: &str,
        zid: u64,
        combat: &mut Option<&mut Combat>,
        downed: &mut DownedPlay,
        now: f64,
        player: Vec3,
        dt: f32,
    ) {
        let Some(run) = self.running.get(bid).copied() else { return };
        let Some(zb) = z.list.iter_mut().find(|q| q.id == zid) else {
            self.running.remove(bid);
            return;
        };
        if zb.health.is_dead() {
            self.running.remove(bid);
            return;
        }
        match run {
            Running::Charge { speed, damage } => {
                let (next, arrived) = charge_step(zb.position, player, speed, dt);
                zb.position = next;
                if arrived {
                    hurt(combat, downed, now, damage);
                    self.running.remove(bid);
                }
            }
            Running::Burrow { left } => {
                let left = left - dt;
                if left > 0.0 {
                    zb.position.y -= BURROW_SINK_MPS * dt;
                    self.running.insert(bid.to_string(), Running::Burrow { left });
                } else {
                    // The player's own height keeps the reappearance on their floor (inside worlds too).
                    let x = player.x + REAPPEAR_M;
                    let zz = player.z + REAPPEAR_M;
                    zb.position = Vec3::new(x, player.y, zz);
                    self.running.remove(bid);
                }
            }
        }
    }
}

/// One stomp or charge hit on the player, through the knocked-down path like fire damage.
fn hurt(combat: &mut Option<&mut Combat>, downed: &mut DownedPlay, now: f64, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    if let Some(c) = combat.as_deref_mut() {
        let _ = c.take_damage_with_downed(&[amount], &mut downed.machine, now, true);
    }
}

/// The scream: the nearest `count` zombies within `radius` walk toward the boss.
fn call_zombies(z: &mut Zombies, boss: u64, at: Vec3, count: u32, radius: f32) {
    let mut left = count;
    for zb in &mut z.list {
        if left == 0 {
            break;
        }
        if zb.id == boss || zb.health.is_dead() || zb.position.distance(at) > radius {
            continue;
        }
        zb.brain.walk_to_spot(at);
        left -= 1;
    }
}

/// Heals every zombie (the boss too) within `radius` by `amount`.
fn heal_near(z: &mut Zombies, at: Vec3, radius: f32, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    for zb in &mut z.list {
        if !zb.health.is_dead() && zb.position.distance(at) <= radius {
            zb.health.heal(amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_step_moves_flat_toward_the_player() {
        let (next, arrived) = charge_step(Vec3::ZERO, Vec3::new(10.0, 5.0, 0.0), 4.0, 1.0);
        assert!(!arrived);
        assert!((next.x - 4.0).abs() < 1e-4);
        assert!(next.y.abs() < 1e-4, "a charge stays flat");
    }

    #[test]
    fn charge_step_arrives_within_reach() {
        let (next, arrived) = charge_step(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), 10.0, 1.0);
        assert!(arrived);
        assert!((next.x - 2.0).abs() < 1e-4, "it stops at the player, not past them");
    }

    #[test]
    fn charge_step_on_the_player_is_an_arrival() {
        let (next, arrived) = charge_step(Vec3::new(1.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 1.0), 4.0, 0.1);
        assert!(arrived);
        assert_eq!(next, Vec3::new(1.0, 0.0, 1.0));
    }
}
