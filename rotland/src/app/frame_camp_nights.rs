//! Per-frame camp nights orchestration: rhythm, spawning, wall damage, breach, and attacker orders.

use std::sync::atomic::{AtomicBool, Ordering};

use game::camp_nights::{
    AttackerOrder, CampNightEvent, CampNightInput, NightKind, NightZombie, event_is_danger,
    event_message,
};
use game::zombie::ZombieState;
use glam::Vec2;

use super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};
use super::test_flags::CampNightFlag;
use crate::hud::NotificationKind;

/// Re-issues `BangAt` only when the attacker is idle, wandering, or eating.
fn should_reissue(state: ZombieState) -> bool {
    matches!(
        state,
        ZombieState::Idle | ZombieState::Wander | ZombieState::Eat
    )
}

/// Steps camp nights once per frame, spawns night/yard attackers, applies wall damage, and sends orders.
pub(super) fn update_camp_nights(
    dt: f32,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    let Some(site) = world
        .world_gen
        .as_ref()
        .and_then(|g| g.settlements().first())
        .cloned()
    else {
        return;
    };
    let (Some(play_state), Some(zombies)) = (play.play.as_mut(), actors.zombies.as_mut()) else {
        return;
    };

    static FORCED: AtomicBool = AtomicBool::new(false);
    if let Some(flag) = session.test_flags.camp_night
        && session.test_flags.siege_count.is_none()
        && !FORCED.swap(true, Ordering::Relaxed)
    {
        play_state.camp.nights.set_test_mode(true);
        let kind = match flag {
            CampNightFlag::Probe => NightKind::Probe,
            _ => NightKind::Siege,
        };
        play_state
            .camp
            .nights
            .force_tonight(kind, play.clock.day, play.hour);
    }

    let wall_radius = play_state
        .camp
        .upgrade_view
        .guard_inputs()
        .map_or(20.0, |(layout, _)| layout.wall_radius); // data: camp_layout.json wallRadius

    let near_dist = play_state.camp.nights.config().near_camp_m + wall_radius;
    let walls_level = play_state.camp.upgrades.walls_level;
    let wall_hp = play_state.camp.upgrades.wall_hp;
    let wall_hp_max = play_state.camp.effects().wall_hp_max;

    let out = {
        let night_zombies: Vec<NightZombie<'_>> = zombies
            .list
            .iter()
            .filter(|z| {
                !z.health.is_dead()
                    && Vec2::new(z.position.x - site.center.x, z.position.z - site.center.z)
                        .length()
                        <= near_dist
            })
            .map(|z| NightZombie {
                id: z.id,
                kind: z.kind.as_str(),
                position: z.position,
                banging: z.brain.state() == ZombieState::Bang,
            })
            .collect();

        let input = CampNightInput {
            dt,
            day: play.clock.day,
            hour: play.hour,
            camp_center: site.center,
            camp_yaw: site.yaw,
            wall_radius,
            player: actors.player,
            walls_level,
            wall_hp,
            wall_hp_max,
            zombies: &night_zombies,
        };
        play_state.camp.nights.tick(input)
    };

    if out.wall_damage > 0.0 {
        play_state.camp.upgrades.damage_walls(out.wall_damage);
    }

    for ev in out.events {
        match ev {
            CampNightEvent::SpawnAttack {
                size,
                brutes,
                spawn_dist,
                ..
            } => {
                let ids = play_state.spawn_camp_night_attack(
                    size,
                    brutes,
                    spawn_dist,
                    site.center,
                    zombies,
                    &world.physics,
                );
                play_state.camp.nights.set_attackers(ids);
            }
            CampNightEvent::SpawnYard { size } => {
                let _ = play_state.spawn_camp_night_attack(
                    size,
                    0,
                    0.0,
                    site.center,
                    zombies,
                    &world.physics,
                );
            }
            CampNightEvent::WallsBreached => {
                zombies.forget_flow();
            }
            _ => {}
        }

        if let Some(msg) = event_message(&ev) {
            let kind = if event_is_danger(&ev) {
                NotificationKind::Danger
            } else if matches!(ev, CampNightEvent::WarningStarted { .. }) {
                NotificationKind::Warning
            } else {
                NotificationKind::Info
            };
            ui.hud.notify(msg, kind);
        }
    }

    for (id, order) in out.orders {
        let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) else {
            continue;
        };
        let state = z.brain.state();
        match order {
            AttackerOrder::BangAt(spot) if should_reissue(state) => z.brain.bang_at(spot),
            AttackerOrder::EnterYard(spot)
                if matches!(
                    state,
                    ZombieState::Idle | ZombieState::Bang | ZombieState::Eat
                ) =>
            {
                z.brain.walk_to_spot(spot);
            }
            AttackerOrder::BangAt(_) | AttackerOrder::EnterYard(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_wiring_reissue_allows_idle_wander_eat_only() {
        assert!(should_reissue(ZombieState::Idle));
        assert!(should_reissue(ZombieState::Wander));
        assert!(should_reissue(ZombieState::Eat));

        assert!(!should_reissue(ZombieState::Investigate));
        assert!(!should_reissue(ZombieState::Chase));
        assert!(!should_reissue(ZombieState::Attack));
        assert!(!should_reissue(ZombieState::Dead));
        assert!(!should_reissue(ZombieState::Scream));
        assert!(!should_reissue(ZombieState::Bang));
    }
}
