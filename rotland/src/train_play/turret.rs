//! The gun turret car (QF): every cooldown the nearest zombie in range takes one shot.
//! The aim rule is `game::handcar::turret_target`; the hit reuses the camp guards' unclaimed hit.

use game::DamageInfo;
use glam::{Vec2, Vec3};
use world::WorldGenerator;

use crate::app::state::ActorsState;

use super::TrainWorld;

/// Counts the turret cooldown down and fires when it is ready and the car owns the turret.
pub fn step(dt: f32, actors: &mut ActorsState, train: &mut TrainWorld, wgen: &WorldGenerator) {
    train.turret_cool = (train.turret_cool - dt).max(0.0);
    if train.turret_cool > 0.0 {
        return;
    }
    let Some(hc) = actors.handcar.as_ref() else {
        return;
    };
    if !hc.ups.turret {
        return;
    }
    let up = hc.cfg.upgrades.clone();
    let car = wgen.rail().point_at(train.state.distance).pos;
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    let alive: Vec<(u64, Vec2)> = z
        .list
        .iter()
        .filter(|q| !q.health.is_dead())
        .map(|q| (q.id, Vec2::new(q.position.x, q.position.z)))
        .collect();
    let spots: Vec<Vec2> = alive.iter().map(|(_, p)| *p).collect();
    let Some(i) = game::handcar::turret_target(&spots, car, &up) else {
        return;
    };
    let mut shot = DamageInfo::new(up.turret_damage);
    shot.damage_type = "bullet".to_string();
    z.hit_unclaimed(alive[i].0, shot, Vec3::ZERO);
    train.turret_cool = up.turret_cooldown_s;
}
