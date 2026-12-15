use super::*;

fn cfg() -> LivestockConfig {
    LivestockConfig::from_repo().expect("data/livestock.json loads")
}

fn spec(id: &str) -> SpeciesSpec {
    cfg().species(id).expect("species exists").clone()
}

#[test]
fn config_loads_three_species_and_snare() {
    let c = cfg();
    assert_eq!(c.species.len(), 3);
    assert_eq!(c.snare.catch_species, "rabbit");
    assert!(c.species("rabbit").expect("rabbit").product.is_none());
}

#[test]
fn chicken_lays_eggs_when_fed() {
    let s = spec("chicken");
    let mut a = PennedAnimal::new(&s);
    assert!(a.feed(&s, "apple"));
    let mut rng = LivestockRng::new(1);
    let mut eggs = 0;
    // Ten fed days at 0.8 eggs per day: about 8 eggs (float rounding may leave one short).
    for _ in 0..10 {
        a.stock_days = 1.0;
        eggs += a.advance(&s, 1.0, &mut rng).products;
    }
    assert!((7..=8).contains(&eggs), "eggs {eggs}");
}

#[test]
fn unfed_animal_gets_thin_then_dies() {
    let s = spec("rabbit");
    let mut a = PennedAnimal::new(&s);
    let mut rng = LivestockRng::new(2);
    let out = a.advance(&s, 0.5, &mut rng);
    assert_eq!(out.products, 0);
    assert!(a.is_thin());
    assert!(a.hp < s.max_hp);
    for _ in 0..10 {
        a.advance(&s, 1.0, &mut rng);
    }
    assert!(!a.is_alive());
    assert_eq!(a.hp, 0.0);
    assert!(!a.feed(&s, "apple"), "dead animals take no feed");
}

#[test]
fn wrong_item_is_not_feed() {
    let s = spec("goat");
    let mut a = PennedAnimal::new(&s);
    assert!(!a.feed(&s, "raw_meat"));
    assert_eq!(a.stock_days, 0.0);
}

#[test]
fn goat_milk_amount_and_bad_dt() {
    let s = spec("goat");
    let mut a = PennedAnimal::new(&s);
    a.stock_days = 10.0;
    let mut rng = LivestockRng::new(3);
    assert_eq!(a.advance(&s, f32::NAN, &mut rng), PenOutput::default());
    assert_eq!(a.advance(&s, -1.0, &mut rng), PenOutput::default());
    let mut milk = 0;
    for _ in 0..4 {
        milk += a.advance(&s, 1.0, &mut rng).products;
    }
    assert_eq!(milk, 2, "0.5 milk per day over 4 days");
}

#[test]
fn snare_catch_chance_grows_with_hours() {
    let c = cfg().snare;
    assert_eq!(catch_chance(&c, 0.0), 0.0);
    let one = catch_chance(&c, 1.0);
    assert!((one - c.catch_chance_per_hour).abs() < 1e-6);
    assert!(catch_chance(&c, 10.0) > one);
    assert!(catch_chance(&c, 1000.0) <= 1.0);
}

#[test]
fn snare_placement_needs_a_bush_nearby() {
    let c = cfg().snare;
    assert!(can_place_near_bush(&c, 0.0));
    assert!(can_place_near_bush(&c, c.max_bush_distance_m));
    assert!(!can_place_near_bush(&c, c.max_bush_distance_m + 0.1));
    assert!(!can_place_near_bush(&c, f32::NAN));
}

#[test]
fn snare_catch_rate_matches_data_over_many_hours() {
    let c = cfg().snare;
    let trials = 4000;
    let mut caught = 0;
    let mut rng = LivestockRng::new(99);
    for _ in 0..trials {
        let mut s = Snare::default();
        assert!(s.place());
        if s.advance(&c, 1.0, &mut rng) {
            caught += 1;
        }
    }
    let rate = caught as f32 / trials as f32;
    assert!((rate - c.catch_chance_per_hour).abs() < 0.02, "rate {rate}");
}

#[test]
fn caught_snare_collects_once_and_resets() {
    let c = cfg().snare;
    let mut s = Snare::default();
    assert!(!s.collect(), "nothing to take from an empty snare");
    assert!(s.place());
    assert!(!s.place(), "already set");
    let mut rng = LivestockRng::new(5);
    let mut hit = false;
    for _ in 0..10_000 {
        if s.advance(&c, 1.0, &mut rng) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    assert!(s.collect());
    assert_eq!(s, Snare::default());
}

#[test]
fn wild_spawns_and_lure_numbers_load() {
    let wild = cfg().wild;
    assert!(wild.spawns.iter().all(|s| cfg().species(&s.species).is_some()));
    assert!(wild.lure_range_m > 0.0);
}

#[test]
fn wander_target_stays_in_radius() {
    let home = glam::Vec2::new(10.0, -4.0);
    for i in 0..10 {
        let t = wander_target(home, 6.0, i as f32 / 10.0, 1.0);
        assert!((t - home).length() <= 6.0 + 1e-4);
    }
}

#[test]
fn step_toward_moves_at_most_speed_and_lands() {
    let p = step_toward(glam::Vec2::ZERO, glam::Vec2::new(3.0, 0.0), 1.0, 0.5);
    assert!((p.x - 0.5).abs() < 1e-5);
    assert_eq!(step_toward(p, glam::Vec2::new(0.6, 0.0), 1.0, 1.0), glam::Vec2::new(0.6, 0.0));
}

#[test]
fn hop_height_stays_in_bounds() {
    for i in 0..60 {
        let h = hop_height(i as f32 * 0.05, 0.6, 0.12);
        assert!((0.0..=0.12 + 1e-6).contains(&h));
    }
    assert_eq!(hop_height(0.0, 0.0, 0.12), 0.0);
}

#[test]
fn lure_range_is_inclusive_and_rejects_nan() {
    assert!(lure_in_range(4.0, 4.0));
    assert!(!lure_in_range(4.1, 4.0));
    assert!(!lure_in_range(f32::NAN, 4.0));
}

#[test]
fn idle_bob_is_small_and_species_specific() {
    let (h, p) = (0.12, 0.6);
    let mut rabbit_top: f32 = 0.0;
    let mut chicken_low: f32 = 0.0;
    for i in 0..120 {
        let t = i as f32 * 0.05;
        rabbit_top = rabbit_top.max(idle_bob("rabbit", t, h, p));
        chicken_low = chicken_low.min(idle_bob("chicken", t, h, p));
    }
    assert!((rabbit_top - h).abs() < 1e-3, "rabbit hops the full height");
    assert!((chicken_low + h * 0.5).abs() < 1e-3, "chicken pecks half a hop down");
    assert_eq!(idle_bob("goat", 0.0, h, p), 0.0);
}
