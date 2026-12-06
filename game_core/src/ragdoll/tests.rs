use glam::{Mat4, Vec3};

use super::*;

fn cfg() -> RagdollConfig {
    RagdollConfig::load().expect("data/ragdoll.json loads")
}

/// A simple standing rig in model space (feet at 0, metres).
fn bone(name: &str) -> Option<Vec3> {
    Some(match name {
        "hips" => Vec3::new(0.0, 1.0, 0.0),
        "spine" => Vec3::new(0.0, 1.2, 0.0),
        "neck" => Vec3::new(0.0, 1.5, 0.0),
        "head" => Vec3::new(0.0, 1.6, 0.0),
        "upper_arm_L" => Vec3::new(0.2, 1.45, 0.0),
        "forearm_L" => Vec3::new(0.45, 1.2, 0.0),
        "upper_arm_R" => Vec3::new(-0.2, 1.45, 0.0),
        "forearm_R" => Vec3::new(-0.45, 1.2, 0.0),
        "thigh_L" => Vec3::new(0.1, 0.95, 0.0),
        "shin_L" => Vec3::new(0.1, 0.5, 0.0),
        "thigh_R" => Vec3::new(-0.1, 0.95, 0.0),
        "shin_R" => Vec3::new(-0.1, 0.5, 0.0),
        _ => return None,
    })
}

#[test]
fn config_loads_and_caps_by_preset() {
    let c = cfg();
    assert_eq!(c.cap_for("low"), 0, "Low keeps the cheap death");
    assert!(c.cap_for("medium") > 0);
    assert!(c.cap_for("high") >= c.cap_for("medium"));
    assert_eq!(c.cap_for("unknown"), c.cap_for("medium"));
    assert_eq!(c.segments.len(), 11);
    assert_eq!(c.ground_size(), 9, "a 4 m half width with 1 m cells gives 9 samples a side");
}

#[test]
fn config_rejects_bad_parent_order() {
    let text = r#"{"version":1,"ragdollCapByPreset":{"medium":2},"nearDistanceM":1,"strongKnockM":1,
      "strongImpulseScale":1,"impulseScale":1,"maxSpeedMs":1,"settleSpeedMs":0.1,"settleSeconds":0.5,
      "maxRagdollSeconds":2,"corpseSeconds":10,"sinkSeconds":2,"sinkDepthM":0.5,"corpseCap":5,
      "groundHalfM":3,"groundCellM":1,"segments":[{"name":"a","from":"hips","to":"spine","parent":"b","radius":0.1,
      "limitDeg":10,"mass":1},{"name":"b","from":"spine","to":"neck","parent":null,"radius":0.1,
      "limitDeg":10,"mass":1}]}"#;
    assert!(RagdollConfig::from_json(text).is_err());
}

#[test]
fn layout_has_one_capsule_per_segment_and_joints_meet() {
    let c = cfg();
    let plan = plan_segments(&c, &bone).expect("rig has every bone");
    assert_eq!(plan.len(), c.segments.len());
    for (i, seg) in plan.iter().enumerate() {
        let Some(p) = seg.parent else {
            assert_eq!(i, 0, "only the root has no parent");
            continue;
        };
        assert!(p < i, "parents come first");
        // The child's joint point, moved into the parent's frame, must land on the parent's joint.
        let parent = &plan[p];
        let on_parent = parent.center + parent.rot * seg.parent_anchor;
        let on_child = seg.center + seg.rot * seg.child_anchor;
        assert!(on_parent.distance(on_child) < 1e-4, "joint of {} does not meet its parent", seg.name);
        assert!(seg.half_len > 0.0 && seg.radius > 0.0);
    }
}

#[test]
fn layout_fails_without_a_bone() {
    let c = cfg();
    assert!(plan_segments(&c, &|n: &str| if n == "shin_L" { None } else { bone(n) }).is_none());
}

#[test]
fn layout_is_deterministic() {
    let c = cfg();
    assert_eq!(plan_segments(&c, &bone), plan_segments(&c, &bone));
}

#[test]
fn bones_follow_their_segment_rigidly() {
    let c = cfg();
    let plan = plan_segments(&c, &bone).unwrap();
    let names: Vec<String> = ["root", "hips", "spine", "neck", "head", "upper_arm_L"].iter().map(|s| s.to_string()).collect();
    let parents = vec![None, Some(0), Some(1), Some(2), Some(3), Some(2)];
    let anchors = joint_anchors(&names, &parents, &plan);
    assert_eq!(anchors[0], None, "root has no driving segment");
    assert!(anchors[1].is_some() && anchors[5].is_some());
    // Spawn: every joint sits at its model-space position.
    let globals: Vec<Mat4> = names
        .iter()
        .map(|n| match bone(n) {
            Some(p) => Mat4::from_translation(p),
            None => Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0)),
        })
        .collect();
    let seg_spawn: Vec<Mat4> = plan.iter().map(|s| Mat4::from_rotation_translation(s.rot, s.center)).collect();
    let offsets = joint_offsets(&seg_spawn, &anchors, &globals);
    let back = joint_globals(&seg_spawn, &anchors, &offsets);
    for (a, b) in back.iter().zip(&globals) {
        assert!(a.abs_diff_eq(*b, 1e-4));
    }
    // Move every segment up 1 m: anchored joints move up 1 m too, the unanchored root does not.
    let moved: Vec<Mat4> = seg_spawn.iter().map(|m| Mat4::from_translation(Vec3::Y) * *m).collect();
    let now = joint_globals(&moved, &anchors, &offsets);
    let hip_now = now[1].w_axis.truncate();
    assert!((hip_now - Vec3::new(0.0, 2.0, 0.0)).length() < 1e-4);
    assert!(now[0].abs_diff_eq(globals[0], 1e-6));
}

#[test]
fn pool_cap_never_exceeded_and_oldest_converts() {
    let mut pool = RagdollPool::new(3);
    assert_eq!(pool.admit(1), None);
    assert_eq!(pool.admit(2), None);
    assert_eq!(pool.admit(3), None);
    pool.tick(1.0);
    // Fourth one: the oldest (1) converts to a corpse.
    assert_eq!(pool.admit(4), Some(1));
    assert_eq!(pool.len(), 3);
    assert!(!pool.contains(1));
    assert_eq!(pool.ids().collect::<Vec<_>>(), vec![2, 3, 4]);
    for id in 10..50 {
        pool.admit(id);
        assert!(pool.len() <= 3, "never more than the cap");
    }
}

#[test]
fn pool_cap_zero_refuses_everything() {
    let mut pool = RagdollPool::new(0);
    assert_eq!(pool.admit(1), None);
    assert!(pool.is_empty());
}

#[test]
fn pool_lowering_cap_evicts_oldest_first() {
    let mut pool = RagdollPool::new(4);
    for id in 1..=4 {
        pool.admit(id);
    }
    assert_eq!(pool.set_cap(2), vec![1, 2]);
    assert_eq!(pool.ids().collect::<Vec<_>>(), vec![3, 4]);
}

#[test]
fn pool_remove_settled_frees_a_slot() {
    let mut pool = RagdollPool::new(2);
    pool.admit(1);
    pool.admit(2);
    assert!(pool.remove(1));
    assert!(!pool.remove(1));
    assert_eq!(pool.admit(3), None, "a freed slot takes the new one without eviction");
}

#[test]
fn corpses_over_the_cap_drop_longest_dead_first() {
    let dead = [(1, 5.0), (2, 9.0), (3, 1.0), (4, 7.0)];
    assert!(corpses_to_drop(&dead, 4).is_empty());
    assert_eq!(corpses_to_drop(&dead, 2), vec![2, 4]);
}

#[test]
fn corpse_sinks_only_at_the_end_of_its_life() {
    assert_eq!(sink_offset(10.0, 30.0, 3.0, 0.6), 0.0);
    assert_eq!(sink_offset(27.0, 30.0, 3.0, 0.6), 0.0);
    let mid = sink_offset(28.5, 30.0, 3.0, 0.6);
    assert!(mid > 0.0 && mid < 0.6);
    assert!((sink_offset(30.0, 30.0, 3.0, 0.6) - 0.6).abs() < 1e-6);
}

#[test]
fn settle_after_rest_or_timeout() {
    let mut s = SettleTracker::default();
    // Moving fast: never settles until the timeout (2 s = 100 steps of 0.02 s).
    let mut steps = 0;
    while !s.step(0.02, 3.0, 0.15, 0.6, 2.0) {
        steps += 1;
        assert!(steps < 200, "must time out");
    }
    assert!((99..=101).contains(&steps), "times out at 2 s, got {steps} steps");
    let mut r = SettleTracker::default();
    let mut done = false;
    for _ in 0..40 {
        done = r.step(0.02, 0.05, 0.15, 0.6, 10.0);
        if done {
            break;
        }
    }
    assert!(done, "settles after 0.6 s of rest");
}
