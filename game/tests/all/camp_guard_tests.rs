//! camp guard tests.

use crate::camp_tests_common::*;

#[test]
fn settlement_guard_scans_targets_and_fires() {
    let mut compared = 0;
    let cfg = test_settlement_config();
    let mut guard = SettlementGuard::new("npc_guard_1", Vec3::new(-7.3, 2.7, -17.9), 0.0, &cfg);

    assert_eq!(guard.animation, SettlementGuard::READY_POSE);
    assert!(!guard.alert);
    assert_eq!(guard.shots_fired, 0);
    compared += 3;

    let mut rng = world::DotnetRandom::new(42);
    let zombie_in_range = Vec3::new(-7.3, 0.0, -10.0);

    // Sight interval is 0.5s; advance by 0.6s to acquire the target. The fire timer starts at 0, so the
    // guard shoots at once (Godot SettlementGuard.cs: _fireTimer = 0 until a target is seen)
    let _ = guard.update(0.6, &[zombie_in_range], &mut rng);
    assert!(guard.alert, "guard must become alert when zombie is in range");
    assert!(guard.target_pos.is_some());
    assert_eq!(guard.shots_fired, 1);
    compared += 3;

    // Fire interval is 1.2s; 1.3s later the second shot
    let hit = guard.update(1.3, &[zombie_in_range], &mut rng);
    assert_eq!(guard.shots_fired, 2);
    compared += 1;

    if let Some(dmg) = hit {
        assert_eq!(dmg.amount, 60.0);
        assert_eq!(dmg.damage_type, "bullet");
        compared += 2;
    }

    println!("settlement_guard_scans_targets_and_fires compared {compared} items");
    assert!(compared > 0);
}
