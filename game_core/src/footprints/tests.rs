use super::*;
use glam::{Vec2, Vec3};

fn cfg() -> FootprintConfig {
    FootprintConfig::load().expect("data/footprints.json loads")
}

#[test]
fn a_step_is_due_every_stride_and_feet_alternate() {
    let mut trail = StepTrail::default();
    assert_eq!(step_due(&mut trail, Vec2::ZERO, 0.8), None, "first call only records");
    assert_eq!(step_due(&mut trail, Vec2::new(0.3, 0.0), 0.8), None);
    assert_eq!(step_due(&mut trail, Vec2::new(0.9, 0.0), 0.8), Some(true));
    assert_eq!(step_due(&mut trail, Vec2::new(1.5, 0.0), 0.8), None);
    assert_eq!(step_due(&mut trail, Vec2::new(1.8, 0.0), 0.8), Some(false));
}

#[test]
fn the_pool_is_capped_and_the_oldest_print_goes_first() {
    let c = cfg();
    let mut pool = FootprintPool::new(&c);
    for i in 0..(c.max_footprints + 25) {
        pool.push(Vec3::new(i as f32, 0.0, 0.0), Surface::Snow);
    }
    assert_eq!(pool.len(), c.max_footprints, "cap holds");
    let xs: Vec<f32> = pool.visible().map(|(f, _)| f.pos.x).collect();
    assert!(!xs.contains(&0.0), "the first print was replaced");
    assert!(xs.contains(&((c.max_footprints + 24) as f32)), "the newest print is kept");
}

#[test]
fn prints_fade_out_and_are_gone_after_their_life() {
    let c = cfg();
    let mut pool = FootprintPool::new(&c);
    pool.push(Vec3::ZERO, Surface::Mud);
    assert_eq!(pool.visible().count(), 1);
    pool.tick(c.lifetime_sec - c.fade_sec * 0.5);
    let (_, s) = pool.visible().next().expect("still there while fading");
    assert!(s > 0.0 && s < 1.0, "fading: {s}");
    pool.tick(c.lifetime_sec);
    assert_eq!(pool.visible().count(), 0, "gone after the lifetime");
    assert_eq!(pool.scale_at(c.lifetime_sec), 0.0);
}

#[test]
fn snow_and_swamp_always_take_prints_and_wet_ground_too() {
    let c = cfg();
    assert_eq!(c.surface_for("snow", 0.0), Some(Surface::Snow));
    assert_eq!(c.surface_for("swamp", 0.0), Some(Surface::Mud));
    assert_eq!(c.surface_for("plains", 0.0), None, "dry grass takes no prints");
    assert_eq!(c.surface_for("plains", 1.0), Some(Surface::Mud), "wet ground does");
}

#[test]
fn walking_on_snow_leaves_prints_and_dry_grass_does_not() {
    // R88: the walk rule leaves prints where the surface rule says so (checked by the scene stats too).
    let c = cfg();
    let mut trail = StepTrail::default();
    let mut snow_prints = 0;
    let mut grass_prints = 0;
    for i in 0..40 {
        let feet = Vec2::new(i as f32 * 0.5, 0.0);
        if step_due(&mut trail, feet, c.stride_m).is_some() {
            if c.surface_for("snow", 0.0).is_some() {
                snow_prints += 1;
            }
            if c.surface_for("plains", 0.0).is_some() {
                grass_prints += 1;
            }
        }
    }
    assert!(snow_prints > 0, "steps on snow leave prints");
    assert_eq!(grass_prints, 0, "dry grass leaves none");
}

#[test]
fn bad_numbers_are_refused() {
    let text = std::fs::read_to_string(paths::repo_path("data/footprints.json")).unwrap();
    assert!(FootprintConfig::from_json(&text).is_ok());
    assert!(FootprintConfig::from_json(&text.replace("\"stride_m\": 0.8", "\"stride_m\": 0.0")).is_err());
}
