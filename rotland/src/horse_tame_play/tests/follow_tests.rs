use super::*;

#[test]
fn horse_tame_ground_feet_stay_within_015m_on_slopes_and_steps() {
    // Fails on the old code: the feet were only the mover's snap (0.3 m), so a 0.5 m drop left the horse floating.
    let wgen = world();
    type Case = (&'static str, f32, Option<(f32, f32)>, f32, f32, f32);
    let cases: [Case; 5] = [
        ("walk up a 20 deg slope", 0.364, None, 1.6, 5.0, 25.0),
        ("gallop down a 20 deg slope", -0.364, None, 4.0, 30.0, 25.0),
        ("gallop up a 20 deg slope", 0.364, None, 4.0, 30.0, 25.0),
        ("trot down a 20 deg slope", -0.364, None, 4.0, 10.0, 25.0),
        ("walk over a 0.5 m step down", 0.0, Some((2980.0, 0.5)), 1.6, 6.0, 25.0),
    ];
    let mut report = Vec::new();
    for (name, slope, step, speed, gap, secs) in cases {
        let phys = slope_physics(slope, step);
        let err = follow_feet_error(&wgen, &phys, slope, step, Walk { dir: 1.0, speed, gap, secs });
        report.push(format!("{name}: {err:.3} m"));
    }
    eprintln!("feet error report: {report:?}");
    for r in &report {
        let err: f32 = r.rsplit(": ").next().unwrap().trim_end_matches(" m").parse().unwrap();
        assert!(err <= 0.15, "{r} (limit 0.15 m)");
    }
}

#[test]
fn horse_tame_coming_home_the_tamed_horse_follows_into_the_camp_zone() {
    // Fails on the old code if the horse stops short of the zone; passes when it walks in with the player.
    let wgen = world();
    let camp = wgen.settlements()[0].center;
    let clear = wgen.config().clear_radius;
    let phys = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let dt = 1.0 / 60.0;
    let start_z = camp.z - clear - 40.0;
    let mut player = Vec3::new(camp.x, ground(camp.x, start_z), start_z);
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 8,
        wild_uid: Some(8),
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(camp.x + 3.0, ground(camp.x + 3.0, start_z), start_z),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    let mut biggest_jump = 0.0f32;
    for _ in 0..(60.0 / dt) as usize {
        if player.z < camp.z {
            player.z += 4.0 * dt;
        }
        player.y = ground(player.x, player.z);
        let before = sim.tamed.as_ref().expect("tamed").position;
        let f = HorseFrame {
            dt,
            player,
            pc: PlayerHorseState { crouch: false, sprint: false, speed: 4.0 },
            camera_forward: Vec3::Z,
            on_surface: true,
            ridden: false,
            wgen: &wgen,
            ground: &ground,
            physics: &phys,
            mover: CharacterMover::new(0.6, 1.6),
        };
        super::follow::step_tamed(&mut sim, &f);
        let after = sim.tamed.as_ref().expect("tamed").position;
        biggest_jump = biggest_jump.max(flat_dist(after, before));
    }
    let horse = sim.tamed.as_ref().expect("tamed").position;
    let inside = wgen.settlements().iter().any(|s| {
        world::SettlementGround::in_clear_zone(std::slice::from_ref(s), player.x, player.z, 0.0, clear)
    });
    assert!(inside, "the player walked into the clear zone");
    let gap = flat_dist(horse, player);
    assert!(gap <= 8.0, "the horse is {gap:.1} m from the player inside the zone (limit 8)");
    assert!(biggest_jump < 1.0, "no teleport: the horse jumped {biggest_jump:.2} m in one frame");
}

#[test]
fn horse_tame_edges_slide_along_a_blocked_edge_and_a_horse_on_one_walks_out() {
    // Before the fix the horse stopped dead at a blocked edge (both axes put back), and a horse that
    // was already on a blocked spot could never leave it.
    use super::follow::slide_xz;
    let wall_x = |p: glam::Vec2| p.x > 10.0;
    // A diagonal wish into the wall: the x part is blocked, so the z part goes through
    assert_eq!(slide_xz(glam::Vec2::new(9.0, 0.0), glam::Vec2::new(10.5, 1.0), &wall_x), glam::Vec2::new(9.0, 1.0));
    // A wall along z: the x part goes through, the z part is blocked
    let wall_z = |p: glam::Vec2| p.y > 10.0;
    assert_eq!(slide_xz(glam::Vec2::new(0.0, 9.0), glam::Vec2::new(0.5, 10.5), &wall_z), glam::Vec2::new(0.5, 9.0));
    // A horse that starts on the blocked side walks out of it
    let mut p = glam::Vec2::new(11.0, 0.0);
    for _ in 0..60 {
        p = slide_xz(p, p + glam::Vec2::new(0.5, 0.0), &wall_x);
    }
    assert!(!wall_x(p), "it walked out of the blocked spot: {p:?}");
}
