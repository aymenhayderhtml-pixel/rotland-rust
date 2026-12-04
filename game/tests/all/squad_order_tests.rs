//! R59-03: squad orders Hold and Stay back, revive by a recruit, order keys, old save compatibility.

use glam::Vec3;

use game::guild::companion::order_keys::{
    cycles, in_order_range, next_order, order_label, order_message,
};
use game::guild::companion::{
    CompanionConfig, CompanionEvent, CompanionSquad, CompanionWorld,
};
use game::guild::{GuildRecruit, GuildRecruits, RecruitOrder, RecruitRole, RecruitState};

fn load_cfg() -> CompanionConfig {
    CompanionConfig::from_repo().expect("data/companions.json should load")
}

fn make_recruit(id: &str, role: RecruitRole, order: RecruitOrder) -> GuildRecruit {
    let mut r = GuildRecruit::new(id, id, role, 1, 15, 100, 30); // new: DECISIONS 2026-11-23
    r.set_order(order);
    r
}

fn free_move(from: Vec3, step: Vec3) -> Vec3 {
    from + step
}

#[test]
fn squad_order_old_states_load_unchanged() {
    let idle: RecruitState = serde_json::from_str("\"idle_at_camp\"").unwrap();
    let follow: RecruitState = serde_json::from_str("\"following_player\"").unwrap();
    let guard: RecruitState = serde_json::from_str("\"guarding_camp\"").unwrap();
    assert_eq!(idle, RecruitState::IdleAtCamp);
    assert_eq!(follow, RecruitState::FollowingPlayer);
    assert_eq!(guard, RecruitState::GuardingCamp);
}

#[test]
fn squad_order_new_states_serialize_snake_case() {
    assert_eq!(
        serde_json::to_string(&RecruitState::HoldingPost).unwrap(),
        "\"holding_post\""
    );
    assert_eq!(
        serde_json::to_string(&RecruitState::StayingBack).unwrap(),
        "\"staying_back\""
    );
}

#[test]
fn squad_order_set_order_hold_and_stay_back() {
    let mut roster = GuildRecruits::new(Vec::new());
    roster
        .add_rescued(make_recruit("h1", RecruitRole::Fighter, RecruitOrder::Follow), 4)
        .unwrap();
    roster.set_order("h1", RecruitOrder::Hold).unwrap();
    assert_eq!(roster.hired()[0].state, RecruitState::HoldingPost);
    roster.set_order("h1", RecruitOrder::StayBack).unwrap();
    assert_eq!(roster.hired()[0].state, RecruitState::StayingBack);
    assert_eq!(roster.hired().len(), 1);
}

#[test]
fn squad_order_can_revive_follow_hold_stayback_only() {
    assert!(RecruitOrder::Follow.can_revive());
    assert!(RecruitOrder::Hold.can_revive());
    assert!(RecruitOrder::StayBack.can_revive());
    assert!(!RecruitOrder::Stay.can_revive());
    assert!(!RecruitOrder::Guard.can_revive());
}

#[test]
fn squad_order_next_order_cycle() {
    assert_eq!(next_order(RecruitOrder::Follow), RecruitOrder::Hold);
    assert_eq!(next_order(RecruitOrder::Hold), RecruitOrder::StayBack);
    assert_eq!(next_order(RecruitOrder::StayBack), RecruitOrder::Follow);
    assert_eq!(next_order(RecruitOrder::Stay), RecruitOrder::Follow);
    assert_eq!(next_order(RecruitOrder::Guard), RecruitOrder::Follow);
    assert!(cycles(RecruitOrder::Follow));
    assert!(cycles(RecruitOrder::Hold));
    assert!(cycles(RecruitOrder::StayBack));
    assert!(!cycles(RecruitOrder::Stay));
    assert!(!cycles(RecruitOrder::Guard));
}

#[test]
fn squad_order_message_text_and_count() {
    assert_eq!(order_message(RecruitOrder::Follow, 1), "Squad: Follow (1 recruit)");
    assert_eq!(order_message(RecruitOrder::Hold, 3), "Squad: Hold here (3 recruits)");
    assert_eq!(order_message(RecruitOrder::StayBack, 3), "Squad: Stay back (3 recruits)");
    assert_eq!(order_message(RecruitOrder::Hold, 0), "No recruit nearby");
}

#[test]
fn squad_order_label_matches_state() {
    assert_eq!(order_label(RecruitState::FollowingPlayer), "Follow");
    assert_eq!(order_label(RecruitState::HoldingPost), "Hold");
    assert_eq!(order_label(RecruitState::StayingBack), "Stay back");
    assert_eq!(order_label(RecruitState::GuardingCamp), "Guard");
    assert_eq!(order_label(RecruitState::IdleAtCamp), "Stay");
    assert_eq!(order_label(RecruitState::Dead), "Stay");
}

#[test]
fn squad_order_in_range_uses_order_range_m() {
    let cfg = load_cfg();
    assert!(in_order_range(0.0, &cfg));
    assert!(in_order_range(25.0, &cfg));
    assert!(!in_order_range(25.5, &cfg));
    assert!(!in_order_range(f32::NAN, &cfg));
}

#[test]
fn squad_order_revive_brings_back_downed_member() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("m1", RecruitRole::Fighter, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::ZERO);
    let mut events = Vec::new();
    squad.damage("m1", 10_000.0, &mut events);
    assert!(squad.draws().find(|d| d.id == "m1").unwrap().health_fraction <= 0.0);

    assert!(squad.revive("m1", &mut events));
    let draw = squad.draws().find(|d| d.id == "m1").unwrap();
    assert!(draw.health_fraction > 0.0);
    assert!(events.contains(&CompanionEvent::Revived {
        companion: "m1".to_string()
    }));
    assert!(!squad.revive("m1", &mut events));
    assert!(!squad.revive("nobody", &mut events));
}

#[test]
fn squad_order_hold_stays_put_when_player_walks_away() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("h1", RecruitRole::Fighter, RecruitOrder::Hold)];
    squad.sync(&hired, Vec3::ZERO);
    let start = squad.draws().find(|d| d.id == "h1").unwrap().position;
    squad.hold_here("h1", start);

    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for i in 0..100 {
        let player = Vec3::new(0.0, 0.0, -2.0 - i as f32 * 0.2); // new: DECISIONS 2026-11-23
        let world = CompanionWorld {
            player,
            player_forward: Vec3::new(0.0, 0.0, -1.0),
            camp: Vec3::ZERO,
            zombies: &[],
        };
        squad.tick(&world, &mut free_move, dt, &mut events);
    }
    let end = squad.draws().find(|d| d.id == "h1").unwrap().position;
    assert!((end - start).length() <= 0.5, "held recruit moved to {end:?}");
}

#[test]
fn squad_order_stay_back_keeps_distance() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("s1", RecruitRole::Fighter, RecruitOrder::StayBack)];
    squad.sync(&hired, Vec3::ZERO);

    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for _ in 0..200 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }
    let pos = squad.draws().find(|d| d.id == "s1").unwrap().position;
    let dist = (pos - world.player).length();
    assert!(dist > 5.0, "stay back came too close: {dist}");
    assert!((11.0..=17.0).contains(&dist), "stay back at {dist} m");
    assert!(pos.z > 0.0, "stay back should be behind the player (+z)");
}

#[test]
fn squad_order_old_companions_config_loads() {
    let cfg = CompanionConfig::from_json("{\"walkSpeed\": 2.4}").unwrap();
    assert!((cfg.order_range_m - 25.0).abs() < 1e-4);
    assert!((cfg.stay_back_distance - 14.0).abs() < 1e-4);
    assert!((cfg.recruit_revive_reach_m - 2.5).abs() < 1e-4);
    let repo = load_cfg();
    assert!((repo.stay_back_distance - 14.0).abs() < 1e-4);
}

#[test]
fn squad_order_stay_back_fights_only_when_hit() {
    use game::guild::companion::CompanionTarget;
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("s2", RecruitRole::Fighter, RecruitOrder::StayBack)];
    squad.sync(&hired, Vec3::ZERO);
    // Zombie about 6 m from the stay-back spot (player at origin, spot 14 m behind on +z).
    let zombies = [CompanionTarget {
        id: 7,
        position: Vec3::new(0.0, 0.0, 20.0),
    }];
    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let dt = 0.05; // new: DECISIONS 2026-12-04 (test step)
    let mut events = Vec::new();
    for _ in 0..100 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }
    let hits = |ev: &[CompanionEvent]| {
        ev.iter()
            .filter(|e| matches!(e, CompanionEvent::Hit { .. }))
            .count()
    };
    assert_eq!(hits(&events), 0, "stay back must not fight unless hit");

    squad.damage("s2", 1.0, &mut events);
    for _ in 0..100 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }
    assert!(hits(&events) > 0, "stay back should fight after being hit");
}
