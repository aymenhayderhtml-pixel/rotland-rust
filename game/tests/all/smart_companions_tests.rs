use game::guild::companion::lines::{
    CompanionLinesConfig, DialogSpeakerState, FactMap, select_best_line,
};
use game::guild::companion::{
    CompanionAiConfig, CompanionConfig, CompanionContext, CompanionEvent, CompanionIntent,
    CompanionSquad, CompanionTarget, CompanionWorld,
};
use game::guild::{GuildRecruit, RecruitRole, RecruitState};
use glam::Vec3;
use physics::PhysicsWorld;

fn make_recruit(id: &str, name: &str, role: RecruitRole, state: RecruitState) -> GuildRecruit {
    let mut r = GuildRecruit::new(id, name, role, 1, 15, 100, 30);
    r.state = state;
    r
}

fn free_move(from: Vec3, step: Vec3) -> Vec3 {
    from + step
}

#[test]
fn companion_ai_and_lines_data_load_from_repo() {
    let ai = CompanionAiConfig::from_repo().expect("data/companion_ai.json should load");
    assert!(ai.mag_size > 0);
    assert!(ai.reload_duration_s > 0.0);
    assert!(ai.heal_duration_s > 0.0);

    let lines = CompanionLinesConfig::from_repo().expect("data/companion_lines.json should load");
    assert!(lines.rules.iter().any(|r| r.id == "low_ammo"));
    assert!(lines.rules.iter().any(|r| r.id == "spotted_brute"));
}

#[test]
fn companion_retreats_when_low_hp_and_zombie_close() {
    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("c1", "Elena", RecruitRole::Fighter, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));
    squad.set_health("c1", 15);

    let start_pos = squad.draws().next().unwrap().position;
    let zombies = [CompanionTarget {
        id: 1,
        position: start_pos + Vec3::new(2.0, 0.0, 0.0),
    }];
    let world = CompanionWorld {
        player: Vec3::new(-10.0, 0.0, 0.0),
        player_forward: Vec3::Z,
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let ctx = CompanionContext::smart();
    let mut events = Vec::new();
    for _ in 0..10 {
        squad.tick_smart(&world, &ctx, &mut free_move, 0.05, &mut events, None, None);
    }

    assert_eq!(squad.member_intent("c1"), Some(CompanionIntent::Retreat));
    let end_pos = squad.draws().next().unwrap().position;
    assert!(
        end_pos.distance(zombies[0].position) > start_pos.distance(zombies[0].position),
        "low-HP companion should move away from close threat"
    );
    assert!(events.iter().any(|e| matches!(e, CompanionEvent::Spoke { .. })));
}

#[test]
fn guard_protects_hurt_player_from_nearby_zombie() {
    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("g1", "Marcus", RecruitRole::Guard, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));

    let zombies = [CompanionTarget {
        id: 9,
        position: Vec3::new(1.5, 0.0, 0.0),
    }];
    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::Z,
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let mut ctx = CompanionContext::smart();
    ctx.player_health_frac = 0.25;

    let mut events = Vec::new();
    squad.tick_smart(&world, &ctx, &mut free_move, 0.1, &mut events, None, None);

    assert_eq!(squad.member_intent("g1"), Some(CompanionIntent::Protect));
    assert!(
        events.iter().any(|e| matches!(e, CompanionEvent::Hit { zombie_id: 9, .. })),
        "protecting guard should engage the zombie threatening the player"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            CompanionEvent::Spoke { line, .. } if line.contains("behind me") || line.contains("line")
        )),
        "guard-specific protect rule should fire, got {events:?}"
    );
}

#[test]
fn companion_heals_with_medkit_when_injured_and_safe() {
    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("h1", "Nora", RecruitRole::Fighter, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));
    squad.set_health("h1", 40);
    squad.set_member_medkits("h1", 2);

    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::Z,
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let ctx = CompanionContext::smart();
    let mut events = Vec::new();
    for _ in 0..30 {
        squad.tick_smart(&world, &ctx, &mut free_move, 0.1, &mut events, None, None);
    }

    assert_eq!(squad.member_medkits("h1"), Some(1));
    assert!(squad.saved_health("h1").unwrap() > 40);
}

#[test]
fn companion_reloads_empty_mag_from_reserve() {
    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("r1", "Cole", RecruitRole::Fighter, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));
    squad.set_member_ammo("r1", 0, 24);

    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::Z,
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let ctx = CompanionContext::smart();
    let mut events = Vec::new();
    for _ in 0..25 {
        squad.tick_smart(&world, &ctx, &mut free_move, 0.1, &mut events, None, None);
    }

    let (mag, reserve) = squad.member_ammo("r1").unwrap();
    assert_eq!(mag, 12);
    assert_eq!(reserve, 12);
}

#[test]
fn companion_takes_cover_behind_wall_from_threat() {
    let mut phys = PhysicsWorld::new();
    // Place a static wall at x=3, z=0 blocking LOS between x=1.5 (cover) and x=8 (zombie).
    let (hx, hy, hz) = (0.4, 2.0, 4.0);
    let mut pts = Vec::new();
    for px in [-hx, hx] {
        for py in [0.0, hy] {
            for pz in [-hz, hz] {
                pts.push([px, py, pz]);
            }
        }
    }
    phys.add_static(&[pts], Vec3::new(3.0, 0.0, 0.0), 0.0, 1.0);

    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("cv1", "Jade", RecruitRole::Fighter, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));
    squad.set_health("cv1", 50);

    let cover_spot = Vec3::new(1.5, 0.0, 0.0);
    let zombies = [CompanionTarget {
        id: 4,
        position: Vec3::new(8.0, 0.0, 0.0),
    }];
    assert!(
        game::guild::companion::cover::has_cover_from(cover_spot, zombies[0].position, Some(&phys)),
        "wall at x=3 should block LOS between x=1.5 and x=8"
    );
    let world = CompanionWorld {
        player: Vec3::new(-3.0, 0.0, 0.0),
        player_forward: Vec3::X,
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let covers = [cover_spot];
    let mut ctx = CompanionContext::smart();
    ctx.cover_candidates = &covers;

    let mut events = Vec::new();
    squad.tick_smart(&world, &ctx, &mut free_move, 0.1, &mut events, None, Some(&phys));
    assert_eq!(squad.member_intent("cv1"), Some(CompanionIntent::TakeCover));
}

#[test]
fn ruskin_dialog_picks_most_specific_rule_and_respects_cooldowns() {
    let lines = CompanionLinesConfig::from_repo().unwrap();
    let mut speaker = DialogSpeakerState::default();

    let mut facts = FactMap::new();
    facts.set_text("event", "reloading");
    facts.set_bool("in_cover", true);

    let first = select_best_line(&lines, &facts, &mut speaker, 6.0).unwrap();
    assert_eq!(first.rule_id, "reloading_in_cover");

    // Immediate second query is blocked by speaker cooldown.
    assert!(select_best_line(&lines, &facts, &mut speaker, 6.0).is_none());

    // After speaker cooldown expires, rule cooldown still blocks reloading_in_cover (12s),
    // so it falls back to generic reloading or another off-cooldown rule.
    speaker.tick(7.0);
    let second = select_best_line(&lines, &facts, &mut speaker, 6.0).unwrap();
    assert_eq!(second.rule_id, "reloading");
}

#[test]
fn companion_announces_low_ammo_and_brute_lines() {
    let cfg = CompanionConfig::from_repo().unwrap();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("s1", "Vance", RecruitRole::Fighter, RecruitState::FollowingPlayer)];
    squad.sync(&hired, Vec3::new(-4.0, 0.0, 0.0));
    squad.set_member_ammo("s1", 2, 0);

    let zombies = [CompanionTarget {
        id: 11,
        position: Vec3::new(6.0, 0.0, 0.0),
    }];
    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::X,
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let mut ctx = CompanionContext::smart();
    ctx.has_brute_near = true;

    let mut events = Vec::new();
    squad.tick_smart(&world, &ctx, &mut free_move, 0.1, &mut events, None, None);

    assert!(
        events.iter().any(|e| matches!(
            e,
            CompanionEvent::Spoke { line, .. } if line == "Brute coming!" || line == "Watch out—big one ahead!"
        )),
        "expected brute callout, got {events:?}"
    );
    assert!(squad.active_bubbles().count() == 1);
}
