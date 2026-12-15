//! V10 W6 Z6: the night chase applied to the live zombies: heat from loud acts, faster and
//! more alert zombies per level, a call that pulls zombies to the player and the level-4 runners.

use game::night_chase::ChaseInput;
use glam::Vec3;
use physics::PhysicsWorld;

use crate::night_chase_play::{self, NightChasePlay};
use crate::region_play::RegionPlay;
use crate::rot_adapt_play::RotAdaptPlay;
use crate::zombies::Zombies;

impl Zombies {
    /// One frame of the night chase. Returns the call noise for the zombie heard list, if any.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_night_chase(
        &mut self,
        dt: f32,
        hour: f32,
        player: Vec3,
        sprinting: bool,
        indoors: bool,
        gunshot: bool,
        physics: &PhysicsWorld,
        chase: &mut NightChasePlay,
        adapt: &mut RotAdaptPlay,
        region: &RegionPlay,
    ) -> Option<game::zombie::Noise> {
        let cfg = night_chase_play::config();
        let near_sq = cfg.heat.near_radius_m * cfg.heat.near_radius_m;
        let zombies_near = self
            .list
            .iter()
            .filter(|z| !z.health.is_dead() && flat_dist_sq(z.position, player) <= near_sq)
            .count();
        let seen = game::chasing::count_chasing_near(
            self.list.iter().map(|z| {
                (
                    z.position,
                    matches!(
                        z.brain.state(),
                        game::zombie::ZombieState::Chase | game::zombie::ZombieState::Attack
                    ),
                )
            }),
            player,
            cfg.heat.seen_radius_m,
        ) > 0;
        let out = chase.step(
            ChaseInput {
                dt,
                hour,
                gunshot,
                sprinting,
                zombies_near,
                seen,
                indoors,
            },
            cfg,
        );
        self.night_speed_mult = out.speed_mult;
        self.night_hearing_mult = out.hearing_mult;
        if out.runners > 0 {
            let ids = self.spawn_ring(
                "runner",
                player,
                out.runners,
                cfg.levels.runner_ring_min_m,
                cfg.levels.runner_ring_max_m,
                physics,
            );
            // Same variant pick and bookkeeping as `rot_adapt_play::spawn_adapted`, after the spawn.
            for id in ids {
                let variant = adapt.spawn_variant(region, player, self.adapt_roll());
                if variant != game::adapt::Variant::Normal {
                    adapt.note_spawn(id, variant);
                    self.adapt.insert(id, adapt.traits(variant));
                }
            }
        }
        if out.call_now && out.call_radius_m > 0.0 {
            Some(game::zombie::Noise {
                position: player,
                radius: out.call_radius_m,
            })
        } else {
            None
        }
    }
}

/// Flat (XZ) squared distance, height ignored.
fn flat_dist_sq(a: Vec3, b: Vec3) -> f32 {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    dx * dx + dz * dz
}
