use glam::Vec2;

use super::*;

fn cfg() -> FireConfig {
    FireConfig::load().expect("data/fire.json loads")
}

fn grass(_: Vec2) -> FuelKind {
    FuelKind::Grass
}

fn nowhere(_: Vec2) -> bool {
    false
}

fn calm() -> FireEnv {
    FireEnv { wind: Vec2::ZERO, wetness: 0.0, raining: false }
}

#[test]
fn data_file_loads_and_roads_water_stone_snow_do_not_burn() {
    let c = cfg();
    for k in [FuelKind::Bare, FuelKind::Road, FuelKind::Water, FuelKind::Stone, FuelKind::Snow] {
        assert!(!c.fuel.def(k).burnable, "{k:?} must not burn");
    }
    for k in [FuelKind::Grass, FuelKind::Bush, FuelKind::Wood] {
        assert!(c.fuel.def(k).burnable, "{k:?} must burn");
    }
}

#[test]
fn downwind_spreads_faster_than_upwind() {
    let c = cfg();
    let down = wind_factor(&c, Vec2::X, Vec2::new(4.0, 0.0));
    let up = wind_factor(&c, -Vec2::X, Vec2::new(4.0, 0.0));
    let side = wind_factor(&c, Vec2::Y, Vec2::new(4.0, 0.0));
    assert!(down > 1.0 && up < 1.0, "down {down} up {up}");
    assert!((side - 1.0).abs() < 1e-5, "sideways is neutral, got {side}");
    assert_eq!(wind_factor(&c, Vec2::X, Vec2::ZERO), 1.0);
}

#[test]
fn fire_moves_east_faster_with_an_east_wind() {
    let (mut east, mut west) = (0, 0);
    for seed in 0..5u64 {
        let mut g = FireGrid::new(cfg(), seed);
        let origin = g.centre((0, 0));
        g.ignite_area(origin, 0.5, 0.0, &grass, &nowhere);
        let env = FireEnv { wind: Vec2::new(4.0, 0.0), wetness: 0.0, raining: false };
        for _ in 0..40 {
            g.step(0.1, &env, origin, &grass, &nowhere);
        }
        for k in g.lit_cells() {
            if k.0 > 0 {
                east += 1;
            } else if k.0 < 0 {
                west += 1;
            }
        }
    }
    assert!(east > west, "east {east} west {west}");
    assert!(west > 0, "fire still reaches upwind, just slower");
}

#[test]
fn roads_and_water_do_not_catch_fire() {
    let road = |_: Vec2| FuelKind::Road;
    let mut g = FireGrid::new(cfg(), 1);
    let lit = g.ignite_area(Vec2::new(1.0, 1.0), 6.0, 4.0, &road, &nowhere);
    assert_eq!(lit, 0);
    let water = |_: Vec2| FuelKind::Water;
    assert_eq!(g.ignite_area(Vec2::new(1.0, 1.0), 6.0, 4.0, &water, &nowhere), 0);
    assert_eq!(g.counts(), FireCounts::default());
}

#[test]
fn bare_ground_only_gets_a_short_flame_pool() {
    let bare = |_: Vec2| FuelKind::Bare;
    let mut g = FireGrid::new(cfg(), 2);
    let lit = g.ignite_area(Vec2::new(1.0, 1.0), 2.0, 4.0, &bare, &nowhere);
    assert!(lit > 0);
    assert_eq!(g.counts().pools, lit);
    let mut env = calm();
    env.raining = false;
    for _ in 0..50 {
        g.step(0.1, &env, Vec2::new(1.0, 1.0), &bare, &nowhere);
    }
    let c = g.counts();
    assert_eq!(c.burning, 0, "pool goes out");
    assert_eq!(c.burnt, 0, "a pool leaves no char");
}

#[test]
fn rain_puts_fire_out() {
    let mut g = FireGrid::new(cfg(), 3);
    let origin = g.centre((0, 0));
    g.ignite_area(origin, 3.0, 0.0, &grass, &nowhere);
    assert!(g.counts().burning > 0);
    let rain = FireEnv { wind: Vec2::ZERO, wetness: 0.2, raining: true };
    for _ in 0..20 {
        g.step(0.5, &rain, origin, &grass, &nowhere);
    }
    assert_eq!(g.counts().burning, 0, "rain puts the fire out");
}

#[test]
fn soaked_ground_stops_spread_and_puts_fire_out() {
    let c = cfg();
    let wet = c.wet_out;
    let mut g = FireGrid::new(c, 4);
    let origin = g.centre((0, 0));
    g.ignite_area(origin, 0.5, 0.0, &grass, &nowhere);
    let soaked = FireEnv { wind: Vec2::new(4.0, 0.0), wetness: wet.max(0.9), raining: false };
    for _ in 0..40 {
        g.step(0.2, &soaked, origin, &grass, &nowhere);
    }
    assert_eq!(g.counts().burning, 0);
}

#[test]
fn wetness_slows_spread() {
    let c = cfg();
    let def = c.fuel.def(FuelKind::Grass);
    let dry = spread_rate(&c, &def, 1.0, Vec2::X, Vec2::ZERO, 0.0);
    let damp = spread_rate(&c, &def, 1.0, Vec2::X, Vec2::ZERO, 0.4);
    assert!(damp < dry && damp > 0.0);
}

#[test]
fn burning_cells_are_capped() {
    let mut c = cfg();
    c.max_burning = 5;
    let mut g = FireGrid::new(c, 5);
    let origin = g.centre((0, 0));
    g.ignite_area(origin, 30.0, 0.0, &grass, &nowhere);
    assert_eq!(g.counts().burning, 5, "ignite stops at the cap");
    for _ in 0..30 {
        g.step(0.2, &calm(), origin, &grass, &nowhere);
    }
    assert!(g.counts().burning <= 5);
}

#[test]
fn burnt_marks_are_capped_and_turn_to_char() {
    let mut c = cfg();
    c.max_burnt = 3;
    let mut g = FireGrid::new(c, 6);
    let origin = g.centre((0, 0));
    g.ignite_area(origin, 6.0, 0.0, &grass, &nowhere);
    for _ in 0..200 {
        g.step(0.2, &calm(), origin, &grass, &nowhere);
    }
    assert!(g.counts().burnt <= 3);
    assert_eq!(g.counts().burnt, g.burnt_cells().len());
}

#[test]
fn same_seed_gives_the_same_fire() {
    let run = |seed: u64| {
        let mut g = FireGrid::new(cfg(), seed);
        let origin = g.centre((0, 0));
        g.ignite_area(origin, 1.0, 0.0, &grass, &nowhere);
        let env = FireEnv { wind: Vec2::new(2.0, 1.0), wetness: 0.0, raining: false };
        for _ in 0..30 {
            g.step(0.1, &env, origin, &grass, &nowhere);
        }
        g.burning_cells().len() * 1000 + g.burnt_cells().len()
    };
    assert_eq!(run(9), run(9));
}

#[test]
fn camp_safe_cells_never_ignite() {
    let mut g = FireGrid::new(cfg(), 8);
    let origin = g.centre((0, 0));
    let safe = |p: Vec2| p.x > 4.0;
    g.ignite_area(origin, 20.0, 0.0, &grass, &safe);
    for _ in 0..60 {
        g.step(0.2, &calm(), origin, &grass, &safe);
    }
    let lit = g.lit_cells();
    for k in &lit {
        let p = g.centre(*k);
        assert!(p.x <= 4.0, "lit at {p:?} inside the safe zone");
    }
    assert!(!lit.is_empty(), "fire did start outside the zone");
}

#[test]
fn far_fire_burns_out_but_does_not_spread() {
    let mut g = FireGrid::new(cfg(), 10);
    let far = Vec2::new(500.0, 500.0);
    g.ignite_area(far, 1.0, 0.0, &grass, &nowhere);
    let before = g.lit_cells().len();
    for _ in 0..300 {
        g.step(0.1, &calm(), Vec2::ZERO, &grass, &nowhere);
    }
    assert_eq!(g.counts().burning, 0, "far fire still burns out");
    assert_eq!(g.lit_cells().len(), before, "far fire does not spread");
}

#[test]
fn damage_needs_real_flames() {
    let c = cfg();
    assert_eq!(damage_per_s(&c, 0.0, true), 0.0);
    assert!(damage_per_s(&c, 1.0, true) > damage_per_s(&c, 1.0, false));
}

#[test]
fn rolls_are_in_range_and_repeat() {
    for step in 0..200u64 {
        let r = roll(42, (3, -7), step);
        assert!((0.0..1.0).contains(&r));
        assert_eq!(r, roll(42, (3, -7), step));
    }
}
