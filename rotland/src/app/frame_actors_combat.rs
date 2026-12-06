//! Melee combat, tree felling, guard/shove, throwables, bows, and projectiles.

use engine::Input;
use game::zombie::Noise;
use game::Player;
use glam::Vec3;
use winit::event::MouseButton;

use super::state::{ActorsState, PlaySide, RenderState, SessionState, WorldState};
use crate::shooting::TargetWorld;
use crate::{shooting, wildlife};

mod guard;
mod melee;
mod ranged;

pub(super) use guard::step_guard;
pub(super) use melee::step_melee_and_respawn;
#[cfg(test)]
use melee::{keep_waiting_noises, melee_hit_feels};
pub(super) use ranged::step_ranged_and_projectiles;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::test_helpers::{flat_world, load_weapons, MockMeleeWorld, MockZombie};

    #[test]
    fn wire_hit_feel_hit_pause_does_not_retrigger() {
        let bat = load_weapons().get("bat").expect("bat def").clone();
        let physics = flat_world();
        let mut player = Player::new(Vec3::ZERO);
        let mut world = MockMeleeWorld {
            zombies: vec![MockZombie {
                id: 1,
                position: Vec3::new(0.0, 0.0, -1.0),
                health: game::Health::new(100.0),
                knockback: Vec3::ZERO,
            }],
        };
        let mut combat = crate::combat::Combat::new("bat");
        combat.set_weapon(Some(bat));

        let cfg = game::HitFeelConfig::default();
        let mut hit_pause = game::HitPause::new();
        let mut trigger_count = 0u32;

        // Simulate 15 frames at 16ms: swing starts, hits once, pauses for ~45ms, never retriggers.
        for frame in 0..15 {
            let dt = 0.016;
            let paused = hit_pause.tick(dt);
            if !paused {
                let _ = combat.update_with_wear(dt, frame == 0, &mut player, &mut world, &physics, 1.0);
                if combat.hits > 0 {
                    hit_pause.trigger(&cfg);
                    trigger_count += 1;
                }
            }
        }
        assert_eq!(trigger_count, 1);
        assert!(!hit_pause.is_paused());
    }

    #[test]
    fn loop_fix_melee_pause_is_not_triggered_in_a_car() {
        assert!(melee_hit_feels(1, false));
        assert!(!melee_hit_feels(1, true), "no pause or shake while driving");
        assert!(!melee_hit_feels(0, false), "no hit, no pause");
    }

    #[test]
    fn loop_fix_pause_noises_are_kept_for_the_zombies() {
        let at = |radius: f32| Noise { position: Vec3::ZERO, radius };
        // The gunshot waited during the pause; the melee update clears the list, then this frame's noise
        let kept = keep_waiting_noises(vec![at(20.0)], vec![at(6.0)]);
        let radii: Vec<f32> = kept.iter().map(|n| n.radius).collect();
        assert_eq!(radii, vec![20.0, 6.0]);
        assert!(keep_waiting_noises(Vec::new(), Vec::new()).is_empty());
    }
}
