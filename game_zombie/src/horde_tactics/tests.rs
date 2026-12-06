use super::*;
use crate::influence::CampSectors;
use glam::Vec3;

#[test]
fn config_loads_data_file_and_defaults_match() {
    let file_cfg = HordeTacticsConfig::load_default().expect("data/horde_tactics.json must load");
    let def_cfg = HordeTacticsConfig::default();
    assert_eq!(file_cfg, def_cfg);
    assert!((file_cfg.runner.flank_share - 0.65).abs() < 1e-5);
    assert!(file_cfg.learning.clamped_focus_share() < 1.0);
    assert_eq!(file_cfg.pile.max_climb_overs_per_siege, 6);
}

#[test]
fn runner_flank_share_matches_data_and_routes_around_corner() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    let camp = Vec3::ZERO;
    let spawn = Vec3::new(60.0, 0.0, 0.0); // East side
    let mut flankers = 0usize;
    let total = 200usize;
    for i in 0..total {
        let route = plan_attacker_route(
            100 + i as u64,
            "runner",
            spawn,
            camp,
            0.0,
            20.0,
            1.2,
            CampSide::East,
            CampSide::South,
            &cfg,
        );
        if route.role == RouteRole::Flank {
            flankers += 1;
            assert_ne!(route.target_side, CampSide::East, "flanker must target a different wall");
            assert!(route.waypoint.is_some(), "flanker must use an outer corner waypoint");
        } else {
            assert_eq!(route.target_side, CampSide::East);
            assert!(route.waypoint.is_none());
        }
    }
    let share = flankers as f32 / total as f32;
    assert!(
        (share - cfg.runner.flank_share).abs() < 0.10,
        "expected ~{}, got {share}",
        cfg.runner.flank_share
    );
}

#[test]
fn defence_inputs_and_brute_pick_weakest_wall() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    let mut sectors = CampSectors::new(8);
    // Two guards at North gate (-Z) leave South (+Z), East (+X), West (-X) weaker.
    let guards = [
        DefenceGuard { position: Vec3::new(-7.3, 2.7, -17.9), is_tower: false },
        DefenceGuard { position: Vec3::new(7.3, 2.7, -17.9), is_tower: false },
    ];
    let inputs = DefenceInputs {
        camp_center: Vec3::ZERO,
        camp_yaw: 0.0,
        wall_radius: 20.0,
        walls_level: 1,
        wall_hp_frac: 1.0,
        guards: &guards,
        base_part_positions: &[],
    };
    compute_sector_defences(&mut sectors, &inputs, &cfg.defence);
    let side_defs = side_defences_from_sectors(&sectors);
    assert!(
        side_defs[CampSide::North.index()] > side_defs[CampSide::South.index()],
        "North with 2 guards must be stronger than unguarded South: {side_defs:?}"
    );
    // Add breach pressure on South so South becomes strictly weakest.
    let south_sector = sectors.sector_of(0.0, 20.0);
    sectors.add_breach(south_sector, 5.0);
    let weakest_sector = sectors.weakest_or_least_defended();
    let weakest_side = sector_to_side(weakest_sector, sectors.count());
    assert_eq!(weakest_side, CampSide::South);

    // Brute spawned on North still routes to South (weakest wall), via a corner waypoint.
    let brute_route = plan_attacker_route(
        501,
        "brute",
        Vec3::new(0.0, 0.0, -45.0),
        Vec3::ZERO,
        0.0,
        20.0,
        1.2,
        CampSide::North,
        weakest_side,
        &cfg,
    );
    assert_eq!(brute_route.role, RouteRole::WeakWall);
    assert_eq!(brute_route.target_side, CampSide::South);
    assert!(brute_route.waypoint.is_some());
}

#[test]
fn pile_requires_min_count_caps_climbers_and_collapses_when_base_dies() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    let mut tracker = PileTracker::new();
    let camp = Vec3::ZERO;

    // 3 walkers at East wall (< minCountToStack = 4): no pile-up.
    let small: Vec<PileMember> = (1..=3)
        .map(|id| PileMember {
            id,
            kind: "walker".into(),
            position: Vec3::new(21.2, 0.0, id as f32 * 0.4),
            ground_y: 0.0,
            banging: true,
            staggered: false,
            dead: false,
        })
        .collect();
    let out = tracker.step(0.1, &small, true, 2.6, camp, 0.0, 20.0, &cfg.pile);
    assert_eq!(tracker.active_climber_count(), 0);
    assert!(out.overrides.is_empty());

    // 10 walkers at East wall: capped at maxClimbersPerSpot (2), brutes/crawlers excluded.
    let mut crowded: Vec<PileMember> = (1..=10)
        .map(|id| PileMember {
            id,
            kind: "walker".into(),
            position: Vec3::new(21.2, 0.0, (id as f32 - 5.0) * 0.2),
            ground_y: 0.0,
            banging: true,
            staggered: false,
            dead: false,
        })
        .collect();
    for _ in 0..3 {
        tracker.step(0.1, &crowded, true, 2.6, camp, 0.0, 20.0, &cfg.pile);
    }
    assert!(
        tracker.active_climber_count() <= cfg.pile.max_climbers_per_spot,
        "climbers per spot must be capped at {}, got {}",
        cfg.pile.max_climbers_per_spot,
        tracker.active_climber_count()
    );
    assert!(tracker.active_climber_count() >= 1);

    // Kill most base zombies -> remaining climber loses support and drops back down.
    for m in crowded.iter_mut().skip(2) {
        if tracker.role_of(m.id).is_none() {
            m.dead = true;
        }
    }
    for _ in 0..40 {
        tracker.step(0.1, &crowded, true, 2.6, camp, 0.0, 20.0, &cfg.pile);
    }
    assert_eq!(tracker.active_climber_count(), 0);
    assert_eq!(tracker.climbed_over_count(), 0);
}

#[test]
fn pile_climb_over_never_exceeds_siege_cap() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    let mut tracker = PileTracker::new();
    let camp = Vec3::ZERO;
    let mut members: Vec<PileMember> = (1..=20)
        .map(|id| PileMember {
            id,
            kind: "walker".into(),
            position: Vec3::new(21.2, 0.0, ((id % 5) as f32 - 2.0) * 0.3),
            ground_y: 0.0,
            banging: true,
            staggered: false,
            dead: false,
        })
        .collect();

    for _ in 0..400 {
        let out = tracker.step(0.1, &members, true, 2.6, camp, 0.0, 20.0, &cfg.pile);
        for m in &mut members {
            if let Some(ov) = out.overrides.get(&m.id) {
                m.position = ov.position;
            }
        }
    }
    assert_eq!(
        tracker.climbed_over_count(),
        cfg.pile.max_climb_overs_per_siege,
        "climb-overs must cap at {}",
        cfg.pile.max_climb_overs_per_siege
    );
}

#[test]
fn siege_side_counts_biases_focus_side_but_never_100_percent() {
    let mut cfg = HordeTacticsConfig::load_default().unwrap();
    let counts = siege_side_counts(100, Some(CampSide::East), &cfg);
    assert_eq!(counts.iter().sum::<usize>(), 100);
    assert_eq!(counts[CampSide::East.index()], 55);
    assert!(counts[CampSide::North.index()] > 0);
    assert!(counts[CampSide::South.index()] > 0);
    assert!(counts[CampSide::West.index()] > 0);

    // Even if config tries to set focusShare = 1.0, hard cap keeps it below 100%.
    cfg.learning.focus_share = 1.0;
    cfg.learning.max_focus_share = 1.0;
    let capped = siege_side_counts(100, Some(CampSide::South), &cfg);
    assert!(capped[CampSide::South.index()] <= 85);
    assert!(capped[CampSide::North.index()] > 0);
}

#[test]
fn crawler_far_shot_evasion_and_side_counting() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    assert!(!crawler_evades_far_shot(5.0, 0.1, &cfg.crawler));
    assert!(crawler_evades_far_shot(15.0, 0.1, &cfg.crawler));
    assert!(!crawler_evades_far_shot(15.0, 0.9, &cfg.crawler));

    let pts = [
        Vec3::new(0.0, 0.0, -30.0),
        Vec3::new(30.0, 0.0, 0.0),
        Vec3::new(32.0, 0.0, 2.0),
        Vec3::new(-30.0, 0.0, 0.0),
    ];
    assert_eq!(count_by_side(&pts, Vec3::ZERO, 0.0), [1, 2, 0, 1]);
    let _ = to_camp_world(Vec3::ZERO, 0.0, 0.0, 0.0);
}
