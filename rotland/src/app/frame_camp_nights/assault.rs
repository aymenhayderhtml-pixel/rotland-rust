//! Assault phases for camp nights: event handling, wall pile-ups and attacker orders.

use game::camp_nights::{event_is_danger, event_message, AttackerOrder, CampNightEvent, NightKind};
use game::horde_tactics::{plan_attacker_route, CampSide, PileMember};
use game::zombie::ZombieState;
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::{SettlementSite, WorldGenerator};

use super::phases::NightSetup;
use super::{should_reissue, to_camp_side};
use crate::app::state::UiState;
use crate::hud::NotificationKind;
use crate::play::PlayState;
use crate::zombies::Zombies;

/// Handles spawn/breach/over events and their HUD messages.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_events(
    events: Vec<CampNightEvent>,
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    ui: &mut UiState,
    site: &SettlementSite,
    setup: &NightSetup,
    physics: &PhysicsWorld,
) {
    for ev in events {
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
                    &[],
                    spawn_dist,
                    site.center,
                    site.yaw,
                    setup.wall_radius,
                    spot_out,
                    focus_side,
                    setup.weakest_side,
                    zombies,
                    physics,
                );
                play_state.camp.nights.set_attackers(ids);
            }
            CampNightEvent::SpawnYard { size } => {
                let spot_out = play_state.camp.nights.config().attack_spot_out_m;
                let _ = play_state.spawn_camp_night_attack(
                    size,
                    0,
                    &[],
                    0.0,
                    site.center,
                    site.yaw,
                    setup.wall_radius,
                    spot_out,
                    None,
                    setup.weakest_side,
                    zombies,
                    physics,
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
            CampNightEvent::BloodWave {
                wave,
                size,
                specials,
                spawn_dist,
            } => {
                zombies.pile_tracker.reset();
                let focus_side = play_state.camp.nights.attack_focus_side().map(to_camp_side);
                let spot_out = play_state.camp.nights.config().attack_spot_out_m;
                let kinds = play_state.camp.nights.blood_special_kinds();
                let picks: Vec<String> = if kinds.is_empty() {
                    Vec::new()
                } else {
                    let start = wave.saturating_sub(1) % kinds.len();
                    (0..specials)
                        .filter_map(|i| kinds.get((start + i) % kinds.len()).cloned())
                        .collect()
                };
                let ids = play_state.spawn_camp_night_attack(
                    size,
                    0,
                    &picks,
                    spawn_dist,
                    site.center,
                    site.yaw,
                    setup.wall_radius,
                    spot_out,
                    focus_side,
                    setup.weakest_side,
                    zombies,
                    physics,
                );
                play_state.camp.nights.push_attackers(ids);
            }
            CampNightEvent::BloodMoonEnded { reward: true } => {
                let pos = game::camp_nights::to_world(
                    site.center,
                    site.yaw,
                    0.0,
                    -(setup.wall_radius + 2.0),
                );
                let items = play_state.camp.nights.blood_reward().to_vec();
                for (i, entry) in items.iter().enumerate() {
                    play_state.world_items.add(
                        entry.item.clone(),
                        entry.count,
                        pos + Vec3::new(i as f32 * 0.5, 0.0, 0.0),
                    );
                }
            }
            _ => {}
        }

        if let Some(msg) = event_message(&ev) {
            let kind = if event_is_danger(&ev) {
                NotificationKind::Danger
            } else if matches!(
                ev,
                CampNightEvent::WarningStarted { .. } | CampNightEvent::BloodMoonDusk
            ) {
                NotificationKind::Warning
            } else {
                NotificationKind::Info
            };
            ui.hud.notify(msg, kind);
        }
    }
}

/// Steps wall pile-ups during active sieges when walls stand intact.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_piles(
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    world_gen: Option<&WorldGenerator>,
    site: &SettlementSite,
    player: Vec3,
    dt: f32,
    setup: &NightSetup,
) {
    let walls_up = setup.walls_level > 0 && setup.wall_hp > 0.0;
    if play_state.camp.nights.attack_active()
        && play_state.camp.nights.attack_kind() == Some(NightKind::Siege)
    {
        let attackers = play_state.camp.nights.attackers();
        let members: Vec<PileMember> = zombies
            .list
            .iter()
            .filter(|z| attackers.contains(&z.id))
            .map(|z| {
                let ground_y = world_gen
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
        let wall_height = zombies
            .tactics_cfg
            .pile
            .wall_height_for_level(setup.walls_level);
        let pile_cfg = zombies.tactics_cfg.pile.clone();
        let pile_out = zombies.pile_tracker.step(
            dt,
            &members,
            walls_up,
            wall_height,
            site.center,
            site.yaw,
            setup.wall_radius,
            &pile_cfg,
        );
        zombies.pile_overrides = pile_out.overrides;
        zombies.pile_spots = pile_out.spots;
        for id in pile_out.newly_climbed_over {
            if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                z.brain.set_ignores_safe_zone(true);
                z.brain.alert_chase(player);
            }
        }
    } else {
        zombies.pile_overrides.clear();
        zombies.pile_spots.clear();
    }
}

/// Sends each attacker its bang/enter-yard order, respecting pile-ups and siege routes.
pub(super) fn send_orders(
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    player: Vec3,
    site: &SettlementSite,
    setup: &NightSetup,
    orders: Vec<(u64, AttackerOrder)>,
) {
    let spot_out = play_state.camp.nights.config().attack_spot_out_m;
    let main_side = play_state
        .camp
        .nights
        .attack_focus_side()
        .map_or(CampSide::North, to_camp_side);
    let tactics_cfg = zombies.tactics_cfg.clone();

    for (id, order) in orders {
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
                z.brain.alert_chase(player);
            }
            continue;
        }
        match order {
            AttackerOrder::BangAt(default_spot) => {
                if let Some(route) = zombies.siege_routes.get_mut(&id) {
                    if z.kind == "brute"
                        && tactics_cfg.brute.target_weakest
                        && route.target_side != setup.weakest_side
                        && should_reissue(state)
                    {
                        *route = plan_attacker_route(
                            id,
                            &z.kind,
                            z.position,
                            site.center,
                            site.yaw,
                            setup.wall_radius,
                            spot_out,
                            main_side,
                            setup.weakest_side,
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
