use super::*;

fn cfg() -> WorldAgingConfig {
    WorldAgingConfig {
        first_day: 1,
        lamp_dead_per_day: 0.02,
        lamp_dead_max_share: 0.6,
        loot_fresh_per_day: 0.03,
        loot_fresh_floor: 0.25,
        vine_per_day: 0.02,
        vine_max_share: 0.5,
        vine_max_strips: 3,
        vine_height_m: 1.6,
        vine_width_m: 0.25,
        vine_spread_m: 1.0,
        seed: 9137,
    }
}

fn lamp_grid() -> Vec<(f32, f32)> {
    (0..40).flat_map(|i| (0..40).map(move |j| (i as f32 * 7.0, j as f32 * 7.0))).collect()
}

#[test]
fn no_decay_on_first_day_or_before() {
    let c = cfg();
    assert_eq!(lamp_dead_share(&c, 1), 0.0);
    assert_eq!(lamp_dead_share(&c, 0), 0.0);
    assert!(lamp_grid().iter().all(|&(x, z)| !lamp_is_dead(&c, x, z, 1)));
}

#[test]
fn lamp_share_grows_then_hits_floor() {
    let c = cfg();
    let mut last = 0.0;
    for day in 1..=60 {
        let s = lamp_dead_share(&c, day);
        assert!(s >= last, "share fell on day {day}");
        assert!(s <= c.lamp_dead_max_share + 1e-6);
        last = s;
    }
    assert!((lamp_dead_share(&c, 60) - c.lamp_dead_max_share).abs() < 1e-6);
    // The floor keeps some lamps lit even on the oldest day.
    let alive = lamp_grid().iter().filter(|&&(x, z)| !lamp_is_dead(&c, x, z, 60)).count();
    assert!(alive > 0);
}

#[test]
fn dead_lamps_stay_dead() {
    let c = cfg();
    for &(x, z) in &lamp_grid() {
        let mut was_dead = false;
        for day in 1..=60 {
            let dead = lamp_is_dead(&c, x, z, day);
            assert!(!was_dead || dead, "lamp came back on day {day}");
            was_dead = dead;
        }
    }
}

#[test]
fn fresh_food_chance_falls_to_floor() {
    let c = cfg();
    assert!((fresh_food_chance(&c, 0.8, 1) - 0.8).abs() < 1e-6);
    let mut last = 1.0;
    for day in 1..=60 {
        let f = fresh_food_chance(&c, 0.8, day);
        assert!(f <= last + 1e-6);
        assert!(f >= 0.8 * c.loot_fresh_floor - 1e-6);
        last = f;
    }
    assert!((fresh_food_chance(&c, 0.8, 60) - 0.8 * c.loot_fresh_floor).abs() < 1e-6);
}

#[test]
fn vines_only_grow_and_respect_max_strips() {
    let c = cfg();
    let walls: Vec<WallSpot> = (0..200)
        .map(|i| WallSpot { pos: [i as f32 * 3.0, 0.0, (i * 7 % 50) as f32], yaw: 0.3 })
        .collect();
    let mut last_walls = 0;
    for day in 1..=60 {
        let strips = vine_strips(&c, day, &walls);
        assert!(vine_wall_share(&c, day) <= c.vine_max_share + 1e-6);
        assert!(strips.len() >= last_walls, "vines shrank on day {day}");
        last_walls = strips.len();
        for s in &strips {
            assert_eq!(s.height_m, c.vine_height_m);
            assert_eq!(s.width_m, c.vine_width_m);
        }
    }
    assert!(vine_strips(&c, 1, &walls).is_empty());
    assert!(!vine_strips(&c, 60, &walls).is_empty());
}

#[test]
fn journal_line_and_save_never_go_back() {
    assert_eq!(journal_line(0), "World age: day 1");
    assert_eq!(journal_line(12), "World age: day 12");
    let mut save = WorldAgingSave::default();
    assert_eq!(save.observe(5), 5);
    assert_eq!(save.observe(3), 5);
    assert_eq!(save.observe(9), 9);
}

#[test]
fn config_parses_repo_shape() {
    let text = r#"{"first_day":1,"lamp_dead_per_day":0.02,"lamp_dead_max_share":0.6,
        "loot_fresh_per_day":0.03,"loot_fresh_floor":0.25,"vine_per_day":0.02,
        "vine_max_share":0.5,"vine_max_strips":3,"vine_height_m":1.6,"vine_width_m":0.25,
        "vine_spread_m":1.0,"seed":9137}"#;
    assert_eq!(WorldAgingConfig::from_json(text).unwrap(), cfg());
}
