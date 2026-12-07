use super::*;

#[test]
fn horse_tame_world_water_is_blocked_and_the_camp_is_open() {
    let wgen = world();
    let Some(water) = lake_point(&wgen) else {
        panic!("seed 42 has a lake to test against");
    };
    assert!(super::follow::tamed_blocked(&wgen, water.x, water.y), "the lake is blocked");
    let camp = wgen.settlements()[0].center;
    let open = (0..40).any(|i| {
        let a = i as f32 * 0.25;
        let r = 4.0 + (i % 5) as f32 * 3.0;
        !super::follow::tamed_blocked(&wgen, camp.x + a.cos() * r, camp.z + a.sin() * r)
    });
    assert!(open, "the tamed horse can walk into the camp (some ground there is open)");
}

#[test]
fn horse_tame_world_free_spot_refuses_water_and_wait_outside_when_underground() {
    let wgen = world();
    let physics = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let Some(water) = lake_point(&wgen) else {
        panic!("seed 42 has a lake to test against");
    };
    let wet = Vec3::new(water.x, 0.0, water.y);
    let f = frame(&wgen, &physics, &ground, wet + Vec3::new(10.0, 0.0, 0.0), true);
    assert!(super::follow::free_spot(&f, wet).is_none(), "no free spot in the lake");

    // Underground (not on the surface): the tamed horse stands still and does not teleport
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    let start = Vec3::new(water.x + 300.0, ground(water.x + 300.0, water.y), water.y);
    sim.tamed = Some(TamedHorse {
        id: 5,
        wild_uid: None,
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: start,
        yaw: 0.0,
        clip: "walk".to_string(),
        speed: 1.6,
    });
    let far_player = start + Vec3::new(120.0, 0.0, 0.0);
    let f = frame(&wgen, &physics, &ground, far_player, false);
    super::follow::step_tamed(&mut sim, &f);
    let h = sim.tamed.as_ref().expect("tamed");
    assert_eq!(h.position, start, "it waits outside: no teleport, no walk");
    assert_eq!(h.clip, "idle");
    assert_eq!(sim.tamed_draw_clip, "idle");
}
