//! camp resident tests.

use crate::camp_tests_common::*;

#[test]
fn residents_planned_3_hours_follow_schedule_and_count_jobs() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = test_settlement_config();
    let site = default_test_site();

    let mut camp = CampLifeDirector::new(site, data, &cfg);
    camp.manual_only = true;

    assert_eq!(camp.residents().len(), 6);
    compared += 1;

    assert_eq!(camp.residents()[0].job, CampJob::Woodcutter);
    assert_eq!(camp.residents()[1].job, CampJob::Carrier);
    assert_eq!(camp.residents()[2].job, CampJob::None);
    assert_eq!(camp.residents()[3].job, CampJob::None);
    assert_eq!(camp.residents()[4].job, CampJob::None);
    assert_eq!(camp.residents()[5].job, CampJob::None);
    compared += 6;

    let mut woodcutter_work_samples = 0;
    let mut carrier_work_samples = 0;
    let mut other_work_samples = 0;

    // Simulate 3 hours of game daytime (from hour 11.0 to 14.0):
    // 3 hours = 10,800 game seconds at step 0.5s = 21,600 ticks.
    let game_hour = 12.0;
    let step = 0.5;
    let total_seconds = 3.0 * 3600.0;
    let mut t = 0.0;
    while t < total_seconds {
        camp.tick(step, game_hour, None);

        let r0 = &camp.residents()[0];
        if r0.state == CampState::Work {
            woodcutter_work_samples += 1;
            assert_eq!(r0.job, CampJob::Woodcutter);
        }

        let r1 = &camp.residents()[1];
        if r1.state == CampState::Work {
            carrier_work_samples += 1;
            assert_eq!(r1.job, CampJob::Carrier);
        }

        for r in &camp.residents()[2..6] {
            if r.state == CampState::Work {
                other_work_samples += 1;
            }
        }

        t += step;
    }

    assert!(woodcutter_work_samples > 0, "woodcutter must have worked during 3 daytime hours");
    assert!(carrier_work_samples > 0, "carrier must have worked during 3 daytime hours");
    assert_eq!(other_work_samples, 0, "residents with CampJob::None must never do work");
    compared += 3;

    println!(
        "residents_planned_3_hours_follow_schedule compared {compared} items (woodcutter_samples={woodcutter_work_samples}, carrier_samples={carrier_work_samples})"
    );
    assert!(compared > 0);
}

#[test]
fn resident_greeting_and_per_frame_output() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = test_settlement_config();
    let site = default_test_site();

    let mut camp = CampLifeDirector::new(site, data, &cfg);
    camp.manual_only = true;

    let r_pos = camp.residents()[0].position;
    let player_near = r_pos + Vec3::new(2.0, 0.0, 0.0);

    // manual_only: update() does not tick (like Godot's ManualOnly), so the test ticks by hand
    camp.tick(0.1, 12.0, Some(player_near));
    let outputs: Vec<ResidentOutput> = camp.update(0.0, 12.0, Some(player_near));
    assert_eq!(outputs.len(), 6);
    compared += 1;

    for out in &outputs {
        assert!(!out.id.is_empty());
        assert!(out.role == "villager" || out.role == "survivor");
        assert!(out.model_name == "npc_villager" || out.model_name == "npc_survivor");
        assert!(!out.animation.is_empty());
        compared += 4;
    }

    // Resident 0 greeted player
    let r0 = &camp.residents()[0];
    assert_eq!(r0.greets, 1);
    assert!(r0.is_greeting());
    compared += 2;

    // Output reflects greeting animation
    let outputs_greet: Vec<ResidentOutput> = camp.resident_outputs(Some(player_near));
    assert_eq!(outputs_greet[0].animation, "wave");
    compared += 1;

    // Moving player away and advancing 5 seconds
    let player_far = r_pos + Vec3::new(30.0, 0.0, 0.0);
    for _ in 0..50 {
        camp.tick(0.1, 12.0, Some(player_far));
    }

    // Moving player near again on the same day: no second wave
    camp.tick(0.1, 12.0, Some(player_near));
    assert_eq!(camp.residents()[0].greets, 1, "must only wave once per day");
    compared += 1;

    println!("resident_greeting_and_per_frame_output compared {compared} items");
    assert!(compared > 0);
}

#[test]
fn night_bedtime_and_fire_gathering() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    let cfg = test_settlement_config();
    let site = default_test_site();

    let mut camp = CampLifeDirector::new(site, data, &cfg);
    camp.manual_only = true;

    // Simulate 120s of night (hour 23.0)
    for _ in 0..1200 {
        camp.tick(0.1, 23.0, None);
    }

    // At night, bedtime residents (index < 3) eventually go to bed and hide
    let hidden = camp.count_in(CampState::Hidden);
    let sitting_fire = camp.count_in(CampState::Fire);

    assert!(hidden >= 1, "at night bedtime residents must retire to bed");
    assert!(sitting_fire >= 1, "at night non-bedtime residents must gather at fire");
    compared += 2;

    // Morning comes (hour 8.0): hidden residents wake up
    for _ in 0..50 {
        camp.tick(0.1, 8.0, None);
    }
    let hidden_morning = camp.count_in(CampState::Hidden);
    assert_eq!(hidden_morning, 0, "all residents must wake up in the morning");
    compared += 1;

    println!("night_bedtime_and_fire_gathering compared {compared} items");
    assert!(compared > 0);
}
