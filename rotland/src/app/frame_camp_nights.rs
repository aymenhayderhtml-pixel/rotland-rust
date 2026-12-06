//! Per-frame camp nights orchestration: rhythm, spawning, wall damage, breach, defence inputs,
//! attacker S15 tactics, and pile-up climbing.

use std::sync::atomic::{AtomicBool, Ordering};

use game::camp::guard_posts::is_tower_guard_id;
use game::camp_nights::{
    event_is_danger, event_message, AttackerOrder, CampNightEvent, CampNightInput, NightKind,
    NightZombie, SiegeSide,
};
use game::horde_tactics::{
    plan_attacker_route, side_wall_spot, CampSide, DefenceGuard, DefenceInputs, PileMember,
};
use game::zombie::ZombieState;
use glam::{Vec2, Vec3};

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

fn to_camp_side(side: SiegeSide) -> CampSide {
    CampSide::from_index(side.index())
}

/// Steps camp nights once per frame, updates sector defences, spawns night/yard attackers,
/// steps wall pile-ups, applies wall damage, and sends tactical orders.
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
    let wall_hp_frac = if walls_level > 0 && wall_hp_max > 0.0 {
        (wall_hp / wall_hp_max).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // R83: feed real wall health, camp guards, squad guards, and player base parts into CampSectors.
    let mut def_guards: Vec<DefenceGuard> = Vec::new();
    if let Some(npcs) = actors.camp_npcs.as_ref() {
        for n in npcs.director.fixed_npcs().iter().filter(|n| n.role == "guard") {
            def_guards.push(DefenceGuard {
                position: n.position,
                is_tower: is_tower_guard_id(&n.id),
            });
        }
    }
    for fig in &play.team.figures {
        if fig.draw.health_fraction > 0.0 {
            def_guards.push(DefenceGuard {
                position: fig.draw.position,
                is_tower: false,
            });
        }
    }
    let base_parts: Vec<Vec3> = play
        .build_mode
        .base
        .parts
        .iter()
        .filter(|p| p.hp > 0.0)
        .map(|p| p.position)
        .collect();
    let def_inputs = DefenceInputs {
        camp_center: site.center,
        camp_yaw: site.yaw,
        wall_radius,
        walls_level,
        wall_hp_frac,
        guards: &def_guards,
        base_part_positions: &base_parts,
    };
    let side_defences = zombies.update_camp_defence(&def_inputs);
    play_state.camp.nights.set_side_defences(side_defences);
    let weakest_side = zombies.weakest_camp_side();
    zombies.weakest_wall_spot = Some(side_wall_spot(
        site.center,
        site.yaw,
        wall_radius,
        weakest_side,
        0.0,
        0.0,
    ));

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
            CampNightEvent::WarningStarted { .. } => {
                if let Some(hint) = play_state.camp.nights.pre_siege_hint() {
                    ui.hud.notify(hint, NotificationKind::Warning);
                }
            }
            CampNightEvent::SpawnAttack {
                kind,
                size,
                brutes,
                spawn_dist,
            } => {
                let focus_side = if kind == NightKind::Siege {
                    zombies.pile_tracker.reset();
                    play_state.camp.nights.attack_focus_side().map(to_camp_side)
                } else {
                    None
                };
                let spot_out = play_state.camp.nights.config().attack_spot_out_m;
                let ids = play_state.spawn_camp_night_attack(
                    size,
                    brutes,
                    spawn_dist,
                    site.center,
                    site.yaw,
                    wall_radius,
                    spot_out,
                    focus_side,
                    weakest_side,
                    zombies,
                    &world.physics,
                );
                play_state.camp.nights.set_attackers(ids);
            }
            CampNightEvent::SpawnYard { size } => {
                let spot_out = play_state.camp.nights.config().attack_spot_out_m;
                let _ = play_state.spawn_camp_night_attack(
                    size,
                    0,
                    0.0,
                    site.center,
                    site.yaw,
                    wall_radius,
                    spot_out,
                    None,
                    weakest_side,
                    zombies,
                    &world.physics,
                );
            }
            CampNightEvent::WallsBreached => {
                zombies.forget_flow();
                zombies.pile_overrides.clear();
                zombies.pile_spots.clear();
            }
            CampNightEvent::AttackOver { .. } => {
                zombies.siege_routes.clear();
                zombies.pile_overrides.clear();
                zombies.pile_spots.clear();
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

    // R83: step wall pile-ups during active sieges when walls stand intact.
    let walls_up = walls_level > 0 && wall_hp > 0.0;
    if play_state.camp.nights.attack_active() && play_state.camp.nights.attack_kind() == Some(NightKind::Siege) {
        let attackers = play_state.camp.nights.attackers();
        let wgen = world.world_gen.as_ref();
        let members: Vec<PileMember> = zombies
            .list
            .iter()
            .filter(|z| attackers.contains(&z.id))
            .map(|z| {
                let ground_y = wgen
                    .map(|g| g.height(z.position.x, z.position.z))
                    .unwrap_or(z.position.y);
                PileMember {
                    id: z.id,
                    kind: z.kind.clone(),
                    position: z.position,
                    ground_y,
                    banging: z.brain.state() == ZombieState::Bang,
                    staggered: z.last_out.is_some_and(|o| o.staggered),
                    dead: z.health.is_dead(),
                }
            })
            .collect();
        let wall_height = zombies.tactics_cfg.pile.wall_height_for_level(walls_level);
        let pile_cfg = zombies.tactics_cfg.pile.clone();
        let pile_out = zombies.pile_tracker.step(
            dt,
            &members,
            walls_up,
            wall_height,
            site.center,
            site.yaw,
            wall_radius,
            &pile_cfg,
        );
        zombies.pile_overrides = pile_out.overrides;
        zombies.pile_spots = pile_out.spots;
        for id in pile_out.newly_climbed_over {
            if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                z.brain.set_ignores_safe_zone(true);
                z.brain.alert_chase(actors.player);
            }
        }
    } else {
        zombies.pile_overrides.clear();
        zombies.pile_spots.clear();
    }

    let spot_out = play_state.camp.nights.config().attack_spot_out_m;
    let main_side = play_state
        .camp
        .nights
        .attack_focus_side()
        .map_or(CampSide::North, to_camp_side);
    let tactics_cfg = zombies.tactics_cfg.clone();

    for (id, order) in out.orders {
        if zombies.pile_overrides.contains_key(&id) {
            continue;
        }
        let climbed = zombies.pile_tracker.is_climbed_over(id);
        let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) else {
            continue;
        };
        let state = z.brain.state();
        if climbed {
            if should_reissue(state) {
                z.brain.alert_chase(actors.player);
            }
            continue;
        }
        match order {
            AttackerOrder::BangAt(default_spot) => {
                if let Some(route) = zombies.siege_routes.get_mut(&id) {
                    if z.kind == "brute"
                        && tactics_cfg.brute.target_weakest
                        && route.target_side != weakest_side
                        && should_reissue(state)
                    {
                        *route = plan_attacker_route(
                            id,
                            &z.kind,
                            z.position,
                            site.center,
                            site.yaw,
                            wall_radius,
                            spot_out,
                            main_side,
                            weakest_side,
                            &tactics_cfg,
                        );
                    }
                    if let Some(wp) = route.waypoint {
                        let dist = Vec2::new(z.position.x - wp.x, z.position.z - wp.z).length();
                        if dist <= tactics_cfg.runner.waypoint_reach_m {
                            route.waypoint = None;
                            z.brain.bang_at(route.wall_spot);
                        } else if should_reissue(state)
                            || Vec2::new(z.brain.goal().x - wp.x, z.brain.goal().z - wp.z).length() > 1.0
                        {
                            z.brain.walk_to_spot(wp);
                        }
                    } else if should_reissue(state) {
                        z.brain.bang_at(route.wall_spot);
                    }
                } else if should_reissue(state) {
                    z.brain.bang_at(default_spot);
                }
            }
            AttackerOrder::EnterYard(spot)
                if matches!(
                    state,
                    ZombieState::Idle | ZombieState::Bang | ZombieState::Eat
                ) =>
            {
                z.brain.walk_to_spot(spot);
            }
            AttackerOrder::EnterYard(_) => {}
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
