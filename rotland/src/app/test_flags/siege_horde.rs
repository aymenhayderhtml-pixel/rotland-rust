//! R81/R83 scene helper: spawns `setup.siege_count` zombies arriving around camp with S15/S16 tactics.

use std::f32::consts::TAU;

use game::camp::guard_posts::is_tower_guard_id;
use game::camp_nights::SiegeSide;
use game::horde_tactics::{
    plan_attacker_route, side_wall_spot, siege_side_counts, to_camp_world, CampSide, DefenceGuard,
    DefenceInputs,
};
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};

const SECTORS: usize = 6; // new: DECISIONS 2026-12-06 (6 arrival directions around camp)
const MIN_SPAWN_M: f32 = 45.0; // new: DECISIONS 2026-12-06 (start outside far-LOD enterDistanceM)
const MAX_SPAWN_M: f32 = 95.0; // new: DECISIONS 2026-12-06 (arrive in waves over ~30 s)
const BRUTE_EVERY: usize = 25; // new: DECISIONS 2026-12-06 (about 4 brutes in 100 attackers)

/// Spawns `count` night siege attackers around camp and starts the siege with S15/S16 tactics.
pub(super) fn apply_siege_horde(
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    count: usize,
    focus_override: Option<CampSide>,
    mode: Option<&str>,
) {
    let Some(wgen) = world.world_gen.as_ref() else {
        return;
    };
    let Some(site) = wgen.settlements().first().cloned() else {
        return;
    };
    let (Some(play_state), Some(zombies)) = (play.play.as_mut(), actors.zombies.as_mut()) else {
        return;
    };
    let wall_radius = play_state
        .camp
        .upgrade_view
        .guard_inputs()
        .map_or(20.0, |(layout, _)| layout.wall_radius); // data: camp_layout.json wallRadius
    let spot_out = play_state.camp.nights.config().attack_spot_out_m;
    let walls_level = play_state.camp.upgrades.walls_level;
    let wall_hp = play_state.camp.upgrades.wall_hp;
    let wall_hp_max = play_state.camp.effects().wall_hp_max;
    let wall_hp_frac = if walls_level > 0 && wall_hp_max > 0.0 {
        (wall_hp / wall_hp_max).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Seed CampSectors defence before picking weakest wall for brutes.
    let mut def_guards: Vec<DefenceGuard> = Vec::new();
    if let Some(npcs) = actors.camp_npcs.as_ref() {
        for n in npcs.director.fixed_npcs().iter().filter(|n| n.role == "guard") {
            def_guards.push(DefenceGuard {
                position: n.position,
                is_tower: is_tower_guard_id(&n.id),
            });
        }
    }
    let def_inputs = DefenceInputs {
        camp_center: site.center,
        camp_yaw: site.yaw,
        wall_radius,
        walls_level,
        wall_hp_frac,
        guards: &def_guards,
        base_part_positions: &[],
    };
    let side_defs = zombies.update_camp_defence(&def_inputs);
    play_state.camp.nights.set_side_defences(side_defs);
    if let Some(focus) = focus_override {
        let s = match focus {
            CampSide::North => SiegeSide::North,
            CampSide::East => SiegeSide::East,
            CampSide::South => SiegeSide::South,
            CampSide::West => SiegeSide::West,
        };
        play_state.camp.nights.set_next_siege_focus(Some(s));
    }
    let weakest_side = zombies.weakest_camp_side();
    zombies.weakest_wall_spot = Some(side_wall_spot(
        site.center,
        site.yaw,
        wall_radius,
        weakest_side,
        0.0,
        0.0,
    ));

    let tactics_cfg = zombies.tactics_cfg.clone();
    zombies.pile_tracker.reset();
    zombies.siege_routes.clear();

    let mut ids = Vec::with_capacity(count);
    if mode == Some("flank_and_pile") {
        let focus = focus_override.unwrap_or(CampSide::East);
        let side_counts = siege_side_counts(count, Some(focus), &tactics_cfg);
        let mut spawn_sides = Vec::with_capacity(count);
        for (idx, &n) in side_counts.iter().enumerate() {
            let side = CampSide::from_index(idx);
            for _ in 0..n {
                spawn_sides.push(side);
            }
        }
        // new: DECISIONS 2026-12-06 (short showcase scene spawns near walls so flanking + pile-up happen in ~6 s)
        for (i, side) in spawn_sides.into_iter().enumerate() {
            let kind = if i % 14 == 0 {
                "brute".to_string()
            } else if i % 11 == 5 {
                "crawler".to_string()
            } else if i % 3 == 1 {
                "runner".to_string()
            } else {
                "walker".to_string()
            };
            let dist = if kind == "walker" && side == focus {
                wall_radius + 2.2 + (i % 4) as f32 * 0.8
            } else {
                wall_radius + 6.0 + (i % 5) as f32 * 2.0
            };
            let spread = if kind == "walker" && side == focus {
                ((i % 5) as f32 - 2.0) * 0.04
            } else {
                ((i % 7) as f32 - 3.0) * 0.14
            };
            let angle = side.local_angle() + spread;
            let pt = to_camp_world(site.center, site.yaw, angle.cos() * dist, angle.sin() * dist);
            let y = world
                .physics
                .ground_height(pt.x, pt.z)
                .unwrap_or_else(|| wgen.height(pt.x, pt.z));
            let pos = Vec3::new(pt.x, y, pt.z);
            if let Some(id) = zombies.spawn_kind(&kind, pos) {
                let route = plan_attacker_route(
                    id,
                    &kind,
                    pos,
                    site.center,
                    site.yaw,
                    wall_radius,
                    spot_out,
                    focus,
                    weakest_side,
                    &tactics_cfg,
                );
                if let Some(zb) = zombies.list.iter_mut().find(|zb| zb.id == id) {
                    if let Some(wp) = route.waypoint {
                        zb.brain.walk_to_spot(wp);
                    } else {
                        zb.brain.bang_at(route.wall_spot);
                    }
                }
                zombies.siege_routes.insert(id, route);
                ids.push(id);
            }
        }
    } else {
        let main_side = focus_override.unwrap_or(CampSide::North);
        for i in 0..count {
            let sector = i % SECTORS;
            let slot = i / SECTORS;
            let per_sector = (count / SECTORS).max(1);
            let base_angle = sector as f32 * (TAU / SECTORS as f32);
            let spread = ((slot % 5) as f32 - 2.0) * 0.14;
            let angle = base_angle + spread;
            let t = (slot as f32 + 0.5) / per_sector as f32;
            let dist = MIN_SPAWN_M + (MAX_SPAWN_M - MIN_SPAWN_M) * t.clamp(0.0, 1.0);
            let x = site.center.x + angle.cos() * dist;
            let z = site.center.z + angle.sin() * dist;
            let y = world
                .physics
                .ground_height(x, z)
                .unwrap_or_else(|| wgen.height(x, z));
            let pos = Vec3::new(x, y, z);
            let kind = if i % BRUTE_EVERY == 0 {
                "brute".to_string()
            } else {
                play_state.pick_core_zombie_kind(true).to_string()
            };
            if let Some(id) = zombies.spawn_kind(&kind, pos) {
                let route = plan_attacker_route(
                    id,
                    &kind,
                    pos,
                    site.center,
                    site.yaw,
                    wall_radius,
                    spot_out,
                    main_side,
                    weakest_side,
                    &tactics_cfg,
                );
                if let Some(zb) = zombies.list.iter_mut().find(|zb| zb.id == id) {
                    if let Some(wp) = route.waypoint {
                        zb.brain.walk_to_spot(wp);
                    } else {
                        zb.brain.bang_at(route.wall_spot);
                    }
                }
                zombies.siege_routes.insert(id, route);
                ids.push(id);
            }
        }
    }

    play_state
        .camp
        .nights
        .start_siege_with_attackers(play.clock.day, play.hour, ids);
}
