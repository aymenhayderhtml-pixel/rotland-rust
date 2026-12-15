//! W1-SIM: region simulator tests (60-day invariants, determinism, save round trip, speed).

use std::time::Instant;

use game::region::{RegionConfig, RegionState};

fn config() -> RegionConfig {
    RegionConfig::from_repo().expect("data/region.json loads")
}

fn check_invariants(state: &RegionState, seed: u64, day: i32) {
    for t in &state.territories {
        for (name, v) in [
            ("food", t.food),
            ("defence", t.defence),
            ("horde", t.horde),
            ("threat", t.threat),
        ] {
            assert!(v.is_finite(), "seed {seed} day {day} {} {name} = {v}", t.id);
            assert!(
                v >= 0.0,
                "seed {seed} day {day} {} {name} = {v} is negative",
                t.id
            );
        }
        assert!(
            t.threat <= 1.0,
            "seed {seed} day {day} {} threat = {} > 1",
            t.id,
            t.threat
        );
    }
}

fn run_days(cfg: &RegionConfig, state: &mut RegionState, days: usize, seed: u64) {
    for _ in 0..days {
        state.tick_day(cfg);
        check_invariants(state, seed, state.day);
    }
}

fn owner_summary(state: &RegionState) -> String {
    let mut owners: Vec<(String, usize)> = Vec::new();
    for t in &state.territories {
        if let Some((_, n)) = owners.iter_mut().find(|(o, _)| o == &t.owner) {
            *n += 1;
        } else {
            owners.push((t.owner.clone(), 1));
        }
    }
    owners.sort_by(|a, b| a.0.cmp(&b.0));
    owners
        .into_iter()
        .map(|(o, n)| format!("{o} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn sixty_days_keep_world_moving_and_valid() {
    let cfg = config();
    assert!(
        cfg.territories.len() >= 2,
        "region needs more than one territory"
    );
    for seed in [1u64, 2, 3] {
        let mut state = RegionState::new(&cfg, seed);
        let start_owners: Vec<(String, String)> = state
            .territories
            .iter()
            .map(|t| (t.id.clone(), t.owner.clone()))
            .collect();
        let mut owner_changed = false;
        for _ in 0..60 {
            state.tick_day(&cfg);
            check_invariants(&state, seed, state.day);
            for (id, owner) in &start_owners {
                if let Some(t) = state.get(id)
                    && &t.owner != owner
                {
                    owner_changed = true;
                }
            }
        }
        assert_eq!(state.day, 60, "seed {seed}: day did not advance");
        assert!(owner_changed, "seed {seed}: no owner changed in 60 days");
        assert!(
            state.territories.iter().any(|t| t.owner != "zombies"),
            "seed {seed}: all territories are zombies on day 60"
        );
        println!(
            "seed {seed}: owners day 60: [{}]",
            owner_summary(&state)
        );
    }
}

#[test]
fn same_seed_is_deterministic() {
    let cfg = config();
    for seed in [1u64, 2, 3] {
        let mut a = RegionState::new(&cfg, seed);
        let mut b = RegionState::new(&cfg, seed);
        run_days(&cfg, &mut a, 60, seed);
        run_days(&cfg, &mut b, 60, seed);
        assert_eq!(a, b, "seed {seed}: same seed diverged");
    }
}

#[test]
fn save_at_day_thirty_matches_uninterrupted_run() {
    let cfg = config();
    for seed in [1u64, 2, 3] {
        let mut direct = RegionState::new(&cfg, seed);
        run_days(&cfg, &mut direct, 60, seed);

        let mut first_half = RegionState::new(&cfg, seed);
        run_days(&cfg, &mut first_half, 30, seed);
        let saved = first_half.to_save();
        let mut loaded = RegionState::from_save(&cfg, &saved, seed);
        assert_eq!(loaded.day, 30, "seed {seed}: saved day lost");
        run_days(&cfg, &mut loaded, 30, seed);

        assert_eq!(loaded, direct, "seed {seed}: save/load changed day 60");
    }
}

#[test]
fn three_hundred_sixty_five_ticks_are_fast() {
    let cfg = config();
    let mut state = RegionState::new(&cfg, 1);
    let start = Instant::now();
    for _ in 0..365 {
        state.tick_day(&cfg);
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let avg_ms = elapsed_ms / 365.0;
    let limit_ms = if cfg!(debug_assertions) { 50.0 } else { 5.0 };
    println!("365 ticks in {elapsed_ms:.2} ms ({avg_ms:.4} ms/tick)");
    assert_eq!(state.day, 365, "day should count every tick");
    assert!(
        avg_ms < limit_ms,
        "region tick too slow: {avg_ms:.4} ms/tick (limit {limit_ms} ms)"
    );
}

/// V3 W7-BALANCE: a passive player (no orders at all) should lose the home camp
/// usually between day 90 and 150, not by day 60.
#[test]
fn passive_camp_falls_between_day_90_and_150() {
    let cfg = config();
    let mut falls: Vec<u32> = Vec::new();
    for seed in 1u64..=5 {
        let mut state = RegionState::new(&cfg, seed);
        let mut fell: Option<u32> = None;
        for _ in 0..150 {
            state.tick_day(&cfg);
            check_invariants(&state, seed, state.day);
            let owner = state.get("camp").map(|t| t.owner.clone()).unwrap_or_default();
            if fell.is_none() && owner != "player" {
                fell = Some(state.day as u32);
            }
        }
        // Never falling counts as day 151 (later than the window).
        falls.push(fell.unwrap_or(151));
    }
    let mut sorted = falls.clone();
    sorted.sort_unstable();
    let median = sorted[2];
    let never = falls.iter().filter(|&&d| d == 151).count();
    println!("passive camp fall days (seeds 1..=5): {falls:?}, median {median}");
    assert!(
        (90..=150).contains(&median),
        "passive camp median fall day {median} not in 90..=150 (days {falls:?})"
    );
    assert!(never <= 2, "passive camp survived 150 days on {never} seeds: {falls:?}");
}
