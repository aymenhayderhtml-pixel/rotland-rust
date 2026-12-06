use super::*;
use glam::Vec3;

const DT: f32 = 1.0 / 60.0;

fn run1(s: &mut Spring1, omega: f32, zeta: f32, secs: f32) -> f32 {
    let mut worst = 0.0_f32;
    let frames = (secs / DT).round() as u32;
    for _ in 0..frames {
        s.step(DT, omega, zeta);
        worst = worst.max(s.pos.abs());
    }
    worst
}

#[test]
fn substeps_are_bounded_and_zero_for_bad_dt() {
    assert_eq!(substeps(0.0), 0);
    assert_eq!(substeps(-1.0), 0);
    assert_eq!(substeps(f32::NAN), 0);
    assert!((4..=5).contains(&substeps(DT)), "a 60 Hz frame is 4 or 5 sub-steps");
    assert_eq!(substeps(100.0), MAX_SUBSTEPS);
}

#[test]
fn critically_damped_spring_never_overshoots() {
    let mut s = Spring1 { pos: 1.0, vel: 0.0 };
    for _ in 0..600 {
        s.step(DT, 20.0, 1.0);
        assert!(s.pos >= -1e-4, "crossed zero: {}", s.pos);
        assert!(s.pos <= 1.0 + 1e-6);
    }
    assert!(s.settled(1e-3));
}

#[test]
fn under_damped_spring_overshoots_then_settles() {
    let mut s = Spring1 { pos: 1.0, vel: 0.0 };
    let mut crossed = false;
    for _ in 0..600 {
        s.step(DT, 17.0, 0.35);
        if s.pos < 0.0 {
            crossed = true;
        }
    }
    assert!(crossed, "an under-damped spring should swing past zero");
    assert!(s.settled(1e-2));
}

#[test]
fn zero_dt_and_bad_omega_do_nothing() {
    let mut s = Spring1 { pos: 0.5, vel: 0.2 };
    s.step(0.0, 10.0, 1.0);
    assert_eq!(s, Spring1 { pos: 0.5, vel: 0.2 });
    s.step(DT, 0.0, 1.0);
    assert_eq!(s, Spring1 { pos: 0.5, vel: 0.2 });
    s.step(DT, f32::NAN, 1.0);
    assert_eq!(s, Spring1 { pos: 0.5, vel: 0.2 });
}

#[test]
fn stays_stable_on_a_long_frame() {
    // A 0.5 s hitch must not blow the spring up.
    let mut s = Spring1 { pos: 1.0, vel: 0.0 };
    s.step(0.5, 30.0, 0.2);
    assert!(s.pos.is_finite() && s.pos.abs() <= 1.5);
}

#[test]
fn same_inputs_give_the_same_output() {
    let mut a = Spring1::default();
    let mut b = Spring1::default();
    a.kick(0.7);
    b.kick(0.7);
    let wa = run1(&mut a, 15.0, 0.5, 1.0);
    let wb = run1(&mut b, 15.0, 0.5, 1.0);
    assert_eq!(a, b);
    assert_eq!(wa, wb);
}

#[test]
fn kick_ignores_non_finite_values() {
    let mut s = Spring1::default();
    s.kick(f32::INFINITY);
    s.kick(f32::NAN);
    assert_eq!(s, Spring1::default());
}

#[test]
fn spring3_matches_spring1_per_axis() {
    let mut v = Spring3 { pos: Vec3::new(1.0, 0.0, -0.5), vel: Vec3::ZERO };
    let mut x = Spring1 { pos: 1.0, vel: 0.0 };
    for _ in 0..120 {
        v.step(DT, 12.0, 0.6);
        x.step(DT, 12.0, 0.6);
        assert!((v.pos.x - x.pos).abs() < 1e-6);
    }
    assert!(v.pos.z.abs() < 0.5);
}

#[test]
fn config_loads_from_repo_and_bad_json_is_an_error() {
    let cfg = SpringConfig::load().expect("data/springs.json loads");
    assert_eq!(cfg.version, 1);
    assert!(cfg.recoil_zeta >= 1.0 - 1e-6, "recoil is critically damped");
    assert!(cfg.hit_shove_zeta < 1.0, "hit shove is under-damped");
    assert!(cfg.hit_shove_max_m > 0.0 && cfg.hit_shove_max_m < 1.0);
    assert!(SpringConfig::from_json("{ nope").is_err());
}

#[test]
fn shove_kick_is_flat_clamped_and_zero_without_knock() {
    let cfg = SpringConfig::from_json(
        r#"{"version":1,"recoilOmega":22.0,"recoilZeta":1.0,"hitShoveOmega":17.0,"hitShoveZeta":0.35,"hitShoveMaxM":0.22,"hitShoveImpulseM":0.16,"hitShoveKnockRefM":4.0}"#,
    )
    .unwrap();
    assert_eq!(shove_kick(&cfg, Vec3::ZERO), Vec3::ZERO);
    assert_eq!(shove_kick(&cfg, Vec3::new(0.0, 5.0, 0.0)), Vec3::ZERO, "vertical knock ignored");
    let big = shove_kick(&cfg, Vec3::new(40.0, 0.0, 0.0));
    let small = shove_kick(&cfg, Vec3::new(2.0, 0.0, 0.0));
    assert!((big.length() - 0.16 * 17.0).abs() < 1e-4, "full impulse at the reference or above");
    assert!(small.length() < big.length());
    assert!(big.x > 0.0 && big.z.abs() < 1e-6);
    let mut s = Spring3 { pos: Vec3::ZERO, vel: big };
    for _ in 0..30 {
        step_shove(&mut s, DT, &cfg);
        assert!(s.pos.length() <= cfg.hit_shove_max_m + 1e-5);
    }
    assert!(s.pos.is_finite());
}

#[test]
fn idle_shove_does_not_move() {
    let cfg = SpringConfig::load().expect("springs.json");
    let mut s = Spring3::default();
    step_shove(&mut s, DT, &cfg);
    assert_eq!(s, Spring3::default());
}
