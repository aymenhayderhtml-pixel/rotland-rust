use glam::Vec3;

use super::*;

fn cut(joint: usize) -> LimbCut {
    LimbCut { joint, anchor: Vec3::ZERO, axis: Vec3::Y, subtree: vec![joint] }
}

fn cfg() -> GoreConfig {
    GoreConfig::load().expect("data/gore.json loads")
}

fn wound(joint: usize, age: f32) -> Wound {
    Wound { joint, q: Vec3::ZERO, normal: Vec3::Z, age }
}

#[test]
fn gore_config_loads_and_has_three_limbs() {
    let c = cfg();
    assert_eq!(c.limbs.len(), 3);
    assert_eq!(c.limb_index("head"), Some(2));
    assert!(c.limbs[2].lethal, "the head is lethal");
    assert!(!c.limbs[0].lethal, "an arm is not lethal");
}

#[test]
fn gore_config_rejects_bad_numbers() {
    let text = std::fs::read_to_string(paths::repo_path("data/gore.json")).unwrap();
    let bad = text.replace("\"maxWoundsPerZombie\": 6", "\"maxWoundsPerZombie\": 0");
    assert!(GoreConfig::from_json(&bad).is_err());
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["limbs"] = serde_json::json!([]);
    assert!(GoreConfig::from_json(&v.to_string()).is_err(), "no limbs is refused");
}

#[test]
fn strong_hits_need_big_damage_or_a_strong_type() {
    let c = cfg();
    assert!(!is_strong_hit(&c, 34.9, "melee"), "just under the threshold is not strong");
    assert!(is_strong_hit(&c, 35.0, "melee"), "the threshold itself is strong");
    assert!(is_strong_hit(&c, 12.0, "shotgun"), "a shotgun pellet is strong");
    assert!(is_strong_hit(&c, 5.0, "explosion"), "explosions are strong");
    assert!(!is_strong_hit(&c, 30.0, "bullet"), "a pistol shot is not strong");
    assert!(!is_strong_hit(&c, 60.0, "bullet"), "a pistol headshot (60) is not strong");
    assert!(!is_strong_hit(&c, 75.0, "bullet"), "a rifle shot is not strong");
}

#[test]
fn wound_list_caps_and_drops_the_oldest() {
    let mut list = WoundList::default();
    for j in 0..6 {
        assert!(!list.push(wound(j, 0.0), 6), "no drop below the cap");
    }
    assert!(list.push(wound(9, 0.0), 6), "the seventh mark drops one");
    assert_eq!(list.len(), 6);
    assert_eq!(list.items()[0].joint, 1, "the oldest (joint 0) went first");
    assert_eq!(list.items()[5].joint, 9);
}

#[test]
fn wounds_age_and_dry_out() {
    let mut list = WoundList::default();
    list.push(wound(0, 0.0), 6);
    list.tick(5.0);
    list.tick(16.0);
    let w = list.items()[0];
    assert!((w.age - 21.0).abs() < 1e-5);
    assert!(!is_fresh(&w, 20.0), "after 20 s the mark is dried");
    assert!(is_fresh(&wound(0, 3.0), 20.0));
}

#[test]
fn low_gore_never_removes_a_limb() {
    let c = cfg();
    let mut st = LimbState::default();
    assert!(st.lose(&c, 0, false, cut(3)).is_none(), "Low: no loss");
    assert!(st.lost.is_empty());
    assert!(st.lose(&c, 0, true, cut(3)).is_some());
    assert!(st.lose(&c, 0, true, cut(3)).is_none(), "a lost limb is not lost twice");
}

#[test]
fn losing_the_head_is_lethal_and_an_arm_is_not() {
    let c = cfg();
    let mut st = LimbState::default();
    let arm = st.lose(&c, 0, true, cut(3)).unwrap();
    assert!(!arm.lethal);
    assert!(st.any_lost_non_lethal(&c), "a lost arm weakens the bite");
    let head = st.lose(&c, 2, true, cut(9)).unwrap();
    assert!(head.lethal, "head loss kills the zombie");
}

#[test]
fn pick_limb_takes_the_nearest_limb_in_reach() {
    let c = cfg();
    let st = LimbState::default();
    let at = |name: &str| match name {
        "upper_arm_L" => Some(Vec3::new(0.2, 1.4, 0.0)),
        "upper_arm_R" => Some(Vec3::new(-0.2, 1.4, 0.0)),
        "head" => Some(Vec3::new(0.0, 1.6, 0.0)),
        _ => None,
    };
    assert_eq!(pick_limb(&c, &st, &at, Vec3::new(0.25, 1.4, 0.0), 0.25), Some(0));
    assert_eq!(pick_limb(&c, &st, &at, Vec3::new(0.0, 1.55, 0.0), 0.25), Some(2));
    assert_eq!(pick_limb(&c, &st, &at, Vec3::new(0.0, 1.0, 0.0), 0.25), None, "the chest is not a limb");
}

#[test]
fn pick_limb_skips_lost_limbs() {
    let c = cfg();
    let mut st = LimbState::default();
    st.lose(&c, 0, true, cut(3));
    let at = |name: &str| (name == "upper_arm_L").then_some(Vec3::new(0.2, 1.4, 0.0));
    assert_eq!(pick_limb(&c, &st, &at, Vec3::new(0.2, 1.4, 0.0), 0.25), None);
}

#[test]
fn subtree_walks_down_the_parent_chain() {
    // 0 hips, 1 spine, 2 upper arm, 3 forearm (child of 2), 4 neck (child of 1), 5 head (child of 4)
    let parents = [None, Some(0), Some(1), Some(2), Some(1), Some(4)];
    assert_eq!(subtree_of(&parents, 2), vec![2, 3]);
    assert_eq!(subtree_of(&parents, 4), vec![4, 5]);
    assert_eq!(subtree_of(&parents, 0), vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn loose_limbs_cap_and_drop_the_oldest() {
    let mut loose = LooseLimbs::new(2);
    let piece = |owner: u64| LooseLimb { owner, pos: Vec3::ZERO, vel: Vec3::ZERO, ground: 0.0, yaw: 0.0, spin: 0.0, age: 0.0 };
    assert!(!loose.spawn(piece(1)));
    assert!(!loose.spawn(piece(2)));
    assert!(loose.spawn(piece(3)), "a third piece drops the oldest");
    assert_eq!(loose.len(), 2);
    assert_eq!(loose.items()[0].owner, 2);
}

#[test]
fn loose_limb_falls_lands_and_settles() {
    let p = LooseParams { gravity: 9.8, friction_per_sec: 3.0, life_sec: 12.0 };
    let mut loose = LooseLimbs::new(4);
    loose.spawn(LooseLimb { owner: 1, pos: Vec3::new(0.0, 2.0, 0.0), vel: Vec3::new(2.0, 2.0, 0.0), ground: 0.0, yaw: 0.0, spin: 5.0, age: 0.0 });
    for _ in 0..240 {
        loose.step(1.0 / 60.0, p);
    }
    let it = loose.items()[0];
    assert!(it.pos.y >= 0.0 && it.pos.y < 0.01, "it rests on the ground");
    assert!(it.vel.x.abs() < 0.01, "it slides to a stop");
    assert!(it.spin.abs() < 0.01, "it stops spinning");
}

#[test]
fn loose_limbs_vanish_with_their_owner_or_their_life() {
    let mut loose = LooseLimbs::new(4);
    let piece = |owner: u64, age: f32| LooseLimb { owner, pos: Vec3::ZERO, vel: Vec3::ZERO, ground: 0.0, yaw: 0.0, spin: 0.0, age };
    loose.spawn(piece(1, 0.0));
    loose.spawn(piece(2, 0.0));
    loose.spawn(piece(3, 13.0));
    loose.retain(12.0, &|id| id != 2);
    assert_eq!(loose.len(), 1, "owner 2 is gone and owner 3 is too old");
    assert_eq!(loose.items()[0].owner, 1);
}
