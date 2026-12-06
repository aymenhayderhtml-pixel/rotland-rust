//! Integration tests for R83 horde tactics (S15) and siege learning + save compatibility (S16).

use glam::Vec3;
use game::camp_nights::{
    CampNightEvent, CampNightInput, CampNights, CampNightsConfig, CampNightsSave, NightKind,
    NightZombie, SiegeLearningConfig, SiegeMemory, SiegeSide,
};
use game::horde_tactics::{
    compute_sector_defences, plan_attacker_route, sector_to_side, side_defences_from_sectors,
    siege_side_counts, CampSide, DefenceGuard, DefenceInputs, HordeTacticsConfig, PileMember,
    PileTracker, RouteRole,
};
use game::influence::CampSectors;

fn input_with<'a>(
    day: i32,
    hour: f32,
    zombies: &'a [NightZombie<'a>],
) -> CampNightInput<'a> {
    CampNightInput {
        dt: 1.0,
        day,
        hour,
        camp_center: Vec3::ZERO,
        camp_yaw: 0.0,
        wall_radius: 20.0,
        player: Vec3::ZERO,
        walls_level: 1,
        wall_hp: 500.0,
        wall_hp_max: 500.0,
        zombies,
    }
}

#[test]
fn learning_picks_least_defended_and_most_hit_side_and_caps_share() {
    let cfg = SiegeLearningConfig::default();
    assert!(cfg.clamped_focus_share() < 1.0);
    let mut mem = SiegeMemory::default();
    // North has guards (defence 3.0); East/South/West have 0.0 -> South/East/West are weakest.
    // Give South slightly lower defence (0.2) than East/West (1.0) and North (3.0).
    let defs = [3.0, 1.0, 0.2, 1.0];
    assert_eq!(mem.pick_focus(&defs, &cfg), SiegeSide::South);

    // Record a siege where West took massive hits and was undefended.
    mem.record_siege([0.0, 0.0, 1.0, 40.0], [0.0, 5.0, 5.0, 20.0], &[3.0, 1.0, 1.0, 1.0], &cfg);
    assert_eq!(mem.sieges_recorded, 1);
    assert_eq!(mem.next_focus, Some(SiegeSide::West));

    // Next siege side counts bias West, capped well below 100%.
    let tactics = HordeTacticsConfig::load_default().expect("data/horde_tactics.json");
    let counts = siege_side_counts(80, Some(CampSide::West), &tactics);
    assert_eq!(counts.iter().sum::<usize>(), 80);
    assert!(counts[CampSide::West.index()] > counts[CampSide::North.index()]);
    assert!(counts[CampSide::West.index()] < 80);
    assert!(counts[CampSide::North.index()] > 0);
}

#[test]
fn camp_nights_pre_siege_hint_matches_data_and_persists_in_save() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json");
    let mut nights = CampNights::new(cfg.clone());

    // Defend North, East, West; leave South undefended -> warning picks South and emits hint text.
    nights.set_side_defences([3.0, 2.0, 0.0, 2.0]);
    let out = nights.tick(input_with(5, 12.0, &[]));
    assert!(out.events.iter().any(|e| matches!(e, CampNightEvent::WarningStarted { .. })));
    assert_eq!(nights.next_siege_focus(), Some(SiegeSide::South));
    assert_eq!(
        nights.pre_siege_hint().as_deref(),
        Some("They are coming from the south gate")
    );

    // Override focus to East and verify exact prompt example text.
    nights.set_next_siege_focus(Some(SiegeSide::East));
    assert_eq!(
        nights.pre_siege_hint().as_deref(),
        Some("They are coming from the east gate")
    );

    // Run a siege hitting the West wall so learning remembers it.
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    for _ in 0..30 {
        nights.tick(input_with(5, 21.0, &[]));
    }
    let attacker = [NightZombie {
        id: 11,
        kind: "brute",
        position: Vec3::new(-21.2, 0.0, 0.0),
        banging: true,
    }];
    nights.set_attackers(vec![11]);
    nights.tick(input_with(5, 21.0, &attacker));
    // Morning ends siege -> learning records West hit.
    nights.tick(input_with(6, 6.5, &attacker));
    assert_eq!(nights.siege_memory().sieges_recorded, 1);

    // Save round-trip preserves learning memory.
    let saved = nights.to_save();
    let mut reloaded = CampNights::new(cfg.clone());
    assert!(reloaded.load_save(&saved));
    assert_eq!(reloaded.siege_memory(), nights.siege_memory());

    // Old save JSON without `learning` key loads cleanly with defaults.
    let old_json = serde_json::json!({
        "nextSiegeDay": 10,
        "lastNightDay": 5,
        "pendingYard": false,
        "breached": false
    });
    let mut old_nights = CampNights::new(cfg);
    assert!(old_nights.load_save(&old_json));
    assert_eq!(old_nights.siege_memory().sieges_recorded, 0);
    assert_eq!(old_nights.siege_memory().next_focus, None);
    let _ = CampNightsSave::default();
}

#[test]
fn end_to_end_tactics_flank_weakest_wall_and_pile_cap() {
    let cfg = HordeTacticsConfig::load_default().unwrap();
    let mut sectors = CampSectors::new(8);
    let guards = [DefenceGuard {
        position: Vec3::new(0.0, 2.7, -18.0),
        is_tower: true,
    }];
    let def_in = DefenceInputs {
        camp_center: Vec3::ZERO,
        camp_yaw: 0.0,
        wall_radius: 20.0,
        walls_level: 1,
        wall_hp_frac: 1.0,
        guards: &guards,
        base_part_positions: &[],
    };
    compute_sector_defences(&mut sectors, &def_in, &cfg.defence);
    let side_defs = side_defences_from_sectors(&sectors);
    assert!(side_defs[CampSide::North.index()] > side_defs[CampSide::East.index()]);
    let weak_side = sector_to_side(sectors.weakest_or_least_defended(), sectors.count());

    // Brute targets weakest side; runners split between main and flankers.
    let brute = plan_attacker_route(
        900,
        "brute",
        Vec3::new(0.0, 0.0, -50.0),
        Vec3::ZERO,
        0.0,
        20.0,
        1.2,
        CampSide::North,
        weak_side,
        &cfg,
    );
    assert_eq!(brute.role, RouteRole::WeakWall);
    assert_eq!(brute.target_side, weak_side);

    let mut pile = PileTracker::new();
    let mut members: Vec<PileMember> = (1..=12)
        .map(|id| PileMember {
            id,
            kind: if id == 1 { "brute".into() } else { "walker".into() },
            position: Vec3::new(21.2, 0.0, (id as f32 - 6.0) * 0.2),
            ground_y: 0.0,
            banging: true,
            staggered: false,
            dead: false,
        })
        .collect();
    for _ in 0..300 {
        let out = pile.step(0.1, &members, true, 2.6, Vec3::ZERO, 0.0, 20.0, &cfg.pile);
        for m in &mut members {
            if let Some(ov) = out.overrides.get(&m.id) {
                m.position = ov.position;
            }
        }
    }
    assert!(pile.climbed_over_count() <= cfg.pile.max_climb_overs_per_siege);
    assert!(pile.climbed_over_count() >= 1);
    assert!(!pile.is_climbed_over(1), "brutes never climb walls");
}
