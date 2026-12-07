use std::collections::HashSet;

use game::horses::{
    follow_step, from_save, to_save, HorseCoat, HorseConfig, HorseMode, HorseRecord, HorseSaveData,
    TamedHorse, HORSE_SAVE_ID,
};
use glam::Vec3;

#[test]
fn horse_taming_follow_stay_and_behind_view_teleport() {
    let cfg = HorseConfig::default();
    let player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z; // facing -Z; behind is +Z
    let always_free = |p: Vec3| Some(p);

    let mut horse = TamedHorse {
        id: 1,
        wild_uid: Some(42),
        coat: HorseCoat::Chestnut,
        name: "Roach".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(0.0, 0.0, 25.0),
        yaw: 0.0,
        clip: "gallop".to_string(),
        speed: 9.0,
    };

    // Stay: velocity 0 and idle clip.
    let stay_vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
    assert_eq!(stay_vel, Vec3::ZERO);
    assert_eq!(horse.clip, "idle");
    assert_eq!(horse.speed, 0.0);

    // Follow: catches up with gallop, then trot, walk, and idle.
    horse.mode = HorseMode::Follow;
    let mut saw_gallop = false;
    let mut saw_trot = false;
    let mut saw_walk = false;
    for _ in 0..200 {
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        match horse.clip.as_str() {
            "gallop" => {
                saw_gallop = true;
                assert!((horse.speed - cfg.gallop_speed_mps).abs() < 1e-4);
            }
            "trot" => {
                saw_trot = true;
                assert!((horse.speed - cfg.trot_speed_mps).abs() < 1e-4);
            }
            "walk" => {
                saw_walk = true;
                assert!((horse.speed - cfg.walk_speed_mps).abs() < 1e-4);
            }
            "idle" => break,
            other => panic!("unexpected follow clip: {other}"),
        }
        horse.position += vel * 0.05;
    }
    assert!(saw_gallop && saw_trot && saw_walk);
    assert_eq!(horse.clip, "idle");

    // Standing directly on the player is handled without NaN.
    let mut overlap = horse.clone();
    overlap.position = player_pos;
    let overlap_vel = follow_step(&mut overlap, player_pos, camera_fwd, &always_free, &cfg);
    assert!(overlap_vel.is_finite());

    // Teleport c1: in-view horse NEVER teleports, even past teleportDistanceM.
    let front_pos = Vec3::new(0.0, 0.0, -(cfg.teleport_distance_m + 15.0));
    horse.position = front_pos;
    let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
    assert_eq!(horse.position, front_pos);
    assert_eq!(horse.clip, "gallop");
    assert!((vel.length() - cfg.gallop_speed_mps).abs() < 1e-4);

    // Teleport c2: if free_spot returns None, nothing moves.
    let far_behind = Vec3::new(0.0, 0.0, cfg.teleport_distance_m + 15.0);
    horse.position = far_behind;
    let none_spot = |_: Vec3| None;
    let tp_none_vel = follow_step(&mut horse, player_pos, camera_fwd, &none_spot, &cfg);
    assert_eq!(tp_none_vel, Vec3::ZERO);
    assert_eq!(horse.position, far_behind);

    // Teleport c3: if free_spot returns a point that IS in view, reject it (nothing moves).
    let bad_in_view = |_: Vec3| Some(Vec3::new(0.0, 3.0, -5.0));
    let tp_bad_vel = follow_step(&mut horse, player_pos, camera_fwd, &bad_in_view, &cfg);
    assert_eq!(tp_bad_vel, Vec3::ZERO);
    assert_eq!(horse.position, far_behind);

    // Teleport c4: if free_spot returns an out-of-view point with custom height, land on that exact point.
    let custom_ground = |cand: Vec3| Some(Vec3::new(cand.x + 1.0, 12.5, cand.z));
    let tp_ok_vel = follow_step(&mut horse, player_pos, camera_fwd, &custom_ground, &cfg);
    assert_eq!(tp_ok_vel, Vec3::ZERO);
    assert_eq!(horse.clip, "idle");
    assert_eq!(
        horse.position,
        Vec3::new(1.0, 12.5, cfg.teleport_behind_m)
    );
}

#[test]
fn horse_taming_save_roundtrip_and_missing_or_garbage() {
    assert_eq!(HORSE_SAVE_ID, "horses");

    let horses = vec![TamedHorse {
        id: 7,
        wild_uid: Some(9001),
        coat: HorseCoat::Dapple,
        name: "Cloud".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(12.5, 1.0, -44.25),
        yaw: -1.2,
        clip: "idle".to_string(),
        speed: 0.0,
    }];
    let tamed_ids = vec![9001, 9002];

    let json = to_save(&horses, &tamed_ids);
    let loaded: HorseSaveData = from_save(&json);
    assert_eq!(loaded.horses.len(), 1);
    assert_eq!(loaded.tamed_wild_ids, tamed_ids);

    let expected_rec = HorseRecord::from_horse(&horses[0]);
    assert_eq!(loaded.horses[0], expected_rec);
    assert_eq!(loaded.horses[0].to_horse(), horses[0]);

    let uid_set: HashSet<u64> = loaded.tamed_wild_ids.into_iter().collect();
    assert!(uid_set.contains(&9001));

    // Missing / old save / garbage returns empty list safely.
    for bad in [
        serde_json::Value::Null,
        serde_json::json!({}),
        serde_json::json!("garbage"),
        serde_json::json!({"horses": "not_an_array", "tamed_wild_ids": "bad"}),
    ] {
        let empty = from_save(&bad);
        assert!(empty.horses.is_empty());
        assert!(empty.tamed_wild_ids.is_empty());
    }

    // Partial/loose case records still parse cleanly and skip garbage items.
    let partial = serde_json::json!({
        "horses": [
            42,
            {"id": 3, "coat": "dapple", "mode": "stay", "x": 5.0, "z": -3.0}
        ],
        "tamed_wild_ids": [10, "oops", 20]
    });
    let recovered = from_save(&partial);
    assert_eq!(recovered.horses.len(), 1);
    assert_eq!(recovered.horses[0].coat, HorseCoat::Dapple);
    assert_eq!(recovered.horses[0].mode, HorseMode::Stay);
    assert_eq!(recovered.horses[0].x, 5.0);
    assert_eq!(recovered.tamed_wild_ids, vec![10, 20]);
}

fn sim_follow_run(
    player_speed: f32,
    seconds: f32,
    cfg: &HorseConfig,
) -> (usize, usize, f32, f32) {
    let dt = 1.0_f32 / 60.0;
    let steps = (seconds / dt).round() as usize;
    let mut player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z;
    let always_free = |p: Vec3| Some(p);
    let mut horse = TamedHorse {
        id: 1,
        wild_uid: Some(1),
        coat: HorseCoat::Bay,
        name: "Spirit".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    };

    let mut last_clip = horse.clip.clone();
    let mut segment_sec = 0.0_f32;
    let mut min_gait_sec = f32::MAX;
    let mut total_changes = 0_usize;
    let mut changes_after_5s = 0_usize;
    let mut max_dist = 0.0_f32;
    let mut started_moving = false;

    for i in 0..steps {
        let t = (i as f32) * dt;
        player_pos += camera_fwd * (player_speed * dt);
        let prev_pos = horse.position;
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, cfg);
        assert!(
            horse.position.distance(prev_pos) < 10.0,
            "unexpected teleport at t={t:.2}"
        );
        horse.position += vel * dt;
        max_dist = max_dist.max(horse.position.distance(player_pos));

        if horse.clip != last_clip {
            if started_moving {
                min_gait_sec = min_gait_sec.min(segment_sec);
            }
            total_changes += 1;
            if t >= 5.0 {
                changes_after_5s += 1;
            }
            last_clip = horse.clip.clone();
            segment_sec = 0.0;
            if horse.clip != "idle" {
                started_moving = true;
            }
        }
        segment_sec += dt;
    }
    if started_moving {
        min_gait_sec = min_gait_sec.min(segment_sec);
    }
    (total_changes, changes_after_5s, min_gait_sec, max_dist)
}

#[test]
fn horse_taming_follow_camera_orbit_does_not_move_idle_horse() {
    let cfg = HorseConfig::default();
    let player_pos = Vec3::ZERO;
    let always_free = |p: Vec3| Some(p);
    let dt = 1.0_f32 / 60.0;
    let steps = 300; // 5 s

    for start_pos in [
        Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(0.0, 0.0, 5.0),
    ] {
        let mut horse = TamedHorse {
            id: 1,
            wild_uid: Some(1),
            coat: HorseCoat::Bay,
            name: "Spirit".to_string(),
            mode: HorseMode::Follow,
            position: start_pos,
            yaw: 0.0,
            clip: "idle".to_string(),
            speed: 0.0,
        };
        for i in 0..steps {
            let angle = std::f32::consts::TAU * (i as f32) / (steps as f32);
            let cam_fwd = Vec3::new(-angle.sin(), 0.0, -angle.cos());
            let vel = follow_step(&mut horse, player_pos, cam_fwd, &always_free, &cfg);
            assert_eq!(vel, Vec3::ZERO, "horse moved when camera turned at step {i}");
            assert_eq!(horse.position, start_pos);
            assert_eq!(horse.clip, "idle");
            let _ = dt;
        }
    }
}

#[test]
fn horse_taming_follow_gaits_have_no_flicker_and_stop_stays_idle() {
    let cfg = HorseConfig::default();

    let (total_4, after5_4, min_4, max_dist_4) = sim_follow_run(4.0, 30.0, &cfg);
    assert_eq!(total_4, 2);
    assert_eq!(after5_4, 0);
    assert!(after5_4 <= 2);
    assert!(
        (2.40..=2.60).contains(&min_4),
        "4.0 m/s min gait {min_4:.3}s"
    );
    assert!(max_dist_4 < cfg.teleport_distance_m);

    let (total_7, _, min_7, max_dist_7) = sim_follow_run(7.0, 30.0, &cfg);
    assert_eq!(total_7, 11);
    assert!(
        (1.0..=1.25).contains(&min_7),
        "7.0 m/s min gait {min_7:.3}s"
    );
    assert!(max_dist_7 < cfg.teleport_distance_m);

    let (total_2, _, min_2, max_dist_2) = sim_follow_run(2.0, 30.0, &cfg);
    assert_eq!(total_2, 3);
    assert!(
        (2.80..=3.10).contains(&min_2),
        "2.0 m/s min gait {min_2:.3}s"
    );
    assert!(max_dist_2 < cfg.teleport_distance_m);

    // Player moves at 7.0 m/s for 10 s, then stops for 15 s: horse catches up, stops, and stays idle.
    let dt = 1.0_f32 / 60.0;
    let mut player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z;
    let always_free = |p: Vec3| Some(p);
    let mut horse = TamedHorse {
        id: 2,
        wild_uid: Some(2),
        coat: HorseCoat::Black,
        name: "Shadow".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    };
    for _ in 0..600 {
        player_pos += camera_fwd * (7.0 * dt);
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        horse.position += vel * dt;
    }
    let mut idle_at = None;
    for step in 0..900 {
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        horse.position += vel * dt;
        if horse.clip == "idle" {
            if idle_at.is_none() {
                idle_at = Some(step);
            }
            assert_eq!(vel, Vec3::ZERO);
        } else {
            assert!(idle_at.is_none(), "horse left idle after stopping at step {step}");
        }
    }
    assert!(idle_at.is_some(), "horse never stopped after player stopped");
}
