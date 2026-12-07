//! Grip table parsing, curl fading and joint application tests.

use glam::{Quat, Vec3};

use super::*;

#[test]
fn shared_grips_json_parses_all_classes() {
    let table = GripTable::load_shared();
    for class in [
        GripClass::None,
        GripClass::Pistol,
        GripClass::Rifle,
        GripClass::Shotgun,
        GripClass::Melee1H,
        GripClass::Melee2H,
        GripClass::Spear,
        GripClass::Bow,
        GripClass::Rod,
    ] {
        let p = table.for_class(class);
        assert!((0.0..=1.0).contains(&p.right_thumb));
        assert!((0.0..=1.0).contains(&p.right_fingers));
        assert!((0.0..=1.0).contains(&p.left_thumb));
        assert!((0.0..=1.0).contains(&p.left_fingers));
    }
    assert_eq!(table.for_class(GripClass::None), GripPose::default());
    assert!(table.for_class(GripClass::Melee2H).left_fingers > 0.5);
}

#[test]
fn left_hand_curls_only_while_holding_and_fades_on_change() {
    let table = GripTable::load_shared();
    let mut ctrl = GripController::with_table(table);
    ctrl.set_class_from_table(GripClass::Rifle, table);

    // Right hand curls, left hand stays open when not holding
    for _ in 0..30 {
        ctrl.tick(0.05, false);
    }
    let (rt, rf, lt, lf) = ctrl.curls();
    assert!(rt > 0.8 && rf > 0.8);
    assert!(lt < 0.01 && lf < 0.01);

    // Left hand curls when holding
    for _ in 0..30 {
        ctrl.tick(0.05, true);
    }
    let (_, _, lt2, lf2) = ctrl.curls();
    assert!(lt2 > 0.7 && lf2 > 0.8);

    // Switching to None fades all curls back to 0
    ctrl.set_class_from_table(GripClass::None, table);
    ctrl.tick(0.02, true);
    let (_, _, lt_mid, _) = ctrl.curls();
    assert!(lt_mid > 0.1 && lt_mid < lt2);

    for _ in 0..40 {
        ctrl.tick(0.05, true);
    }
    let (rt_end, rf_end, lt_end, lf_end) = ctrl.curls();
    assert!(rt_end < 0.01 && rf_end < 0.01 && lt_end < 0.01 && lf_end < 0.01);
}

#[test]
fn apply_rotates_only_finger_joints_in_place() {
    let names = [
        "root",
        "hand_R",
        "fingers_1_R",
        "fingers_2_R",
        "thumb_1_R",
        "thumb_2_R",
        "fingers_1_L",
        "fingers_2_L",
        "thumb_1_L",
        "thumb_2_L",
    ];
    let joints = GripJoints::from_names(&names);
    let table = GripTable::load_shared();
    let mut ctrl = GripController::with_table(table);
    ctrl.set_class_from_table(GripClass::Melee2H, table);
    for _ in 0..40 {
        ctrl.tick(0.05, true);
    }

    let mut local = vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE); names.len()];
    ctrl.apply(&joints, &mut local);

    assert_eq!(local[0].1, Quat::IDENTITY);
    assert_eq!(local[1].1, Quat::IDENTITY);
    for i in 2..names.len() {
        assert_ne!(local[i].1, Quat::IDENTITY, "joint {} should be curled", names[i]);
    }
}
