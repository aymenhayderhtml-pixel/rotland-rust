//! Rhythm, defence setup and the night tick for `update_camp_nights`.

use std::sync::atomic::{AtomicBool, Ordering};

use game::building::PlacedPart;
use game::camp::guard_posts::is_tower_guard_id;
use game::camp_nights::{CampNightInput, CampNightOut, NightKind, NightZombie};
use game::horde_tactics::{side_wall_spot, CampSide, DefenceGuard, DefenceInputs};
use game::zombie::ZombieState;
use glam::{Vec2, Vec3};
use world::SettlementSite;

use crate::app::frame_team::TeamFigure;
use crate::app::state::SessionState;
use crate::app::test_flags::CampNightFlag;
use crate::camp_npcs::CampNpcs;
use crate::play::PlayState;
use crate::zombies::Zombies;

/// Values shared by the later night phases, filled by `update_defences`.
pub(super) struct NightSetup {
    pub wall_radius: f32,
    pub near_dist: f32,
    pub walls_level: u8,
    pub wall_hp: f32,
    pub wall_hp_max: f32,
    pub weakest_side: CampSide,
}

/// Forces tonight's attack when a `--camp-night` test flag is set (once per process).
pub(super) fn force_test_night(
    session: &SessionState,
    play_state: &mut PlayState,
    day: i32,
    hour: f32,
) {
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
            .force_tonight(kind, day, hour);
    }
}

/// Feeds wall health, camp/squad guards and base parts into the sector defences, then
/// records the weakest side and its wall spot.
pub(super) fn update_defences(
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    site: &SettlementSite,
    camp_npcs: Option<&CampNpcs>,
    team_figures: &[TeamFigure],
    base_parts_src: &[PlacedPart],
) -> NightSetup {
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
    if let Some(npcs) = camp_npcs {
        for n in npcs.director.fixed_npcs().iter().filter(|n| n.role == "guard") {
            def_guards.push(DefenceGuard {
                position: n.position,
                is_tower: is_tower_guard_id(&n.id),
            });
        }
    }
    for fig in team_figures {
        if fig.draw.health_fraction > 0.0 {
            def_guards.push(DefenceGuard {
                position: fig.draw.position,
                is_tower: false,
            });
        }
    }
    let base_parts: Vec<Vec3> = base_parts_src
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

    NightSetup {
        wall_radius,
        near_dist,
        walls_level,
        wall_hp,
        wall_hp_max,
        weakest_side,
    }
}

/// Collects the zombies near the camp, ticks the night rhythm and returns its output.
#[allow(clippy::too_many_arguments)]
pub(super) fn tick_night(
    play_state: &mut PlayState,
    zombies: &mut Zombies,
    site: &SettlementSite,
    dt: f32,
    day: i32,
    hour: f32,
    player: Vec3,
    setup: &NightSetup,
) -> CampNightOut {
    let night_zombies: Vec<NightZombie<'_>> = zombies
        .list
        .iter()
        .filter(|z| {
            !z.health.is_dead()
                && Vec2::new(z.position.x - site.center.x, z.position.z - site.center.z).length()
                    <= setup.near_dist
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
        day,
        hour,
        camp_center: site.center,
        camp_yaw: site.yaw,
        wall_radius: setup.wall_radius,
        player,
        walls_level: setup.walls_level,
        wall_hp: setup.wall_hp,
        wall_hp_max: setup.wall_hp_max,
        zombies: &night_zombies,
    };
    play_state.camp.nights.tick(input)
}
