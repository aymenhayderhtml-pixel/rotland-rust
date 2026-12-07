use game::horses::{try_feed, WildTameState};

use super::*;

#[test]
fn horse_tame_one_scare_runs_once_for_flee_seconds_then_stays_wary() {
    // Fails on the old code: a spooked horse kept its herd running for the whole 18 s window.
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let start: Vec<(u64, Vec3)> = sim.herds.horses().map(|h| (h.id, h.position)).collect();
    // One loud noise at the herd's centre, heard on the first frame only
    step_frames(&mut sim, player, crouched(), 80, 0.1, Some((CENTER, 30.0)));
    assert_eq!(fleeing(&sim), 0, "no horse is still running after 8 s");
    for (hid, p0) in &start {
        let now = sim.herds.horses().find(|h| h.id == *hid).expect("still here").position;
        assert!(flat_dist(now, *p0) <= 75.0, "a horse ran {} m from where it started", flat_dist(now, *p0));
    }
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "one scare costs 25 once: {}", trust(&sim, id));
    let cfg = HorseConfig::default();
    let mut bag = game::items::Inventory::new();
    bag.add("apple", 1);
    let state = sim.tame.states.get(&id).cloned().expect("state");
    assert!(state.spooked, "still too scared to feed");
    assert!(try_feed(&mut state.clone(), 1.0, &mut bag, &cfg).is_err(), "feeding is refused while spooked");
    // The timer (flee + calm = 18 s) ends: the horse can be fed again
    step_frames(&mut sim, player, crouched(), 110, 0.1, None);
    let state = sim.tame.states.get(&id).cloned().expect("state");
    assert!(!state.spooked, "the spook ends with its timer");
    assert!(try_feed(&mut state.clone(), 1.0, &mut bag, &cfg).is_ok(), "then feeding works");
}

#[test]
fn horse_tame_flight_runs_away_from_a_noise_beyond_the_herd() {
    // Fails on the old code: the next frames re-spooked the herd from the PLAYER's side (north).
    let player = near();
    let (mut sim, _) = herd_near(player);
    let z0 = mean_z(&sim);
    // The noise is 14 m north of the herd's centre, the player 7 m south of it
    step_frames(&mut sim, player, crouched(), 20, 0.1, Some((Vec3::new(100.0, 0.0, 114.0), 25.0)));
    assert!(mean_z(&sim) < z0 - 2.0, "the herd ran south, away from the noise: z {} -> {}", z0, mean_z(&sim));
}
