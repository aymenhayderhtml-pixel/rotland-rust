use game::horses::WildTameState;

use super::*;

#[test]
fn horse_tame_one_shot_costs_trust_once() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let pos = sim.live_wild(id).expect("live").position;
    // The gunshot: it hits the horse (a shot scare) and its noise is in the combined list
    sim.hits.push(id);
    sim.push_shot(pos, 40.0);
    sim.begin_noises(&[(pos, 40.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 15.0).abs() < 1e-3, "a shot costs 45 once: {}", trust(&sim, id));
    // The same noise again next frame: only the timer moves, no trust
    sim.clear_frame_events();
    sim.begin_noises(&[(pos, 40.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 15.0).abs() < 1e-3, "the same shot never costs twice: {}", trust(&sim, id));
}

#[test]
fn horse_tame_other_noise_is_an_ordinary_scare_and_small_noise_is_nothing() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let pos = sim.live_wild(id).expect("live").position;
    sim.begin_noises(&[(pos, 30.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "a loud non-gun noise is a scare (25): {}", trust(&sim, id));

    let (mut quiet, qid) = herd_near(player);
    quiet.tame.states.insert(qid, WildTameState { trust: 60.0, ..Default::default() });
    let qpos = quiet.live_wild(qid).expect("live").position;
    quiet.begin_noises(&[(qpos, 6.0)], &[]);
    taming_pre(&mut quiet, player, crouched(), 0.1);
    assert!(trust(&quiet, qid) >= 60.0 && trust(&quiet, qid) < 60.1, "a small noise (6 m) costs nothing (only the calm gain of one frame)");
}

#[test]
fn horse_tame_calm_trust_caps_at_the_calm_maximum() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    for _ in 0..600 {
        taming_pre(&mut sim, player, crouched(), 0.1);
    }
    let cfg = HorseConfig::default();
    assert!((trust(&sim, id) - cfg.calm_trust_max).abs() < 1e-3, "calm trust stops at {}", cfg.calm_trust_max);
}

#[test]
fn horse_tame_state_ends_when_the_horse_dies() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState::default());
    assert!(sim.hit_wild(id, 1000.0, Vec3::X), "the hit kills it");
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(!sim.tame.states.contains_key(&id), "a dead horse's taming state is removed");
}

#[test]
fn horse_tame_hold_is_only_for_the_approached_horse_and_always_ends() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(sim.live_wild(id).expect("live").calm_hold, "the nearest horse is held");
    let others_held = sim.herds.horses().filter(|h| h.id != id && h.calm_hold).count();
    assert_eq!(others_held, 0, "no other horse is held");

    // The player walks away: the hold ends
    taming_pre(&mut sim, Vec3::new(100.0, 0.0, 40.0), crouched(), 0.1);
    assert!(!sim.live_wild(id).expect("live").calm_hold, "the hold ends when the player leaves");

    // Scared while held: the hold ends too
    taming_pre(&mut sim, player, crouched(), 0.1);
    sim.tame.states.get_mut(&id).expect("state").spooked = true;
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(!sim.live_wild(id).expect("live").calm_hold, "a scared horse is not held");
}

#[test]
fn horse_tame_tamed_promotion_keeps_place_and_yaw_and_the_wild_twin_is_gone() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    let before = sim.live_wild(id).expect("live").clone();
    sim.tame.states.insert(id, WildTameState { trust: 100.0, feeds: 3, calm_trust: 25.0, ..Default::default() });
    let promoted = taming_pre(&mut sim, player, crouched(), 0.1);
    assert_eq!(promoted, Some(id), "the horse is tamed this frame");
    let tamed = sim.tamed.clone().expect("a tamed horse");
    assert_eq!(tamed.position, before.position, "same place");
    assert_eq!(tamed.yaw, before.yaw, "same yaw");
    assert_eq!(tamed.wild_uid, Some(before.wild_uid));
    assert_eq!(tamed.name, "Bay horse", "a plain name until R52");
    assert!(!sim.wild_uid_alive(before.wild_uid), "its wild twin is gone");
    assert!(sim.tamed_wild_ids.contains(&before.wild_uid), "and never spawns wild again");
    assert!(sim.tame.states.is_empty(), "no taming states after a tame");
}

#[test]
fn horse_tame_with_a_tamed_horse_no_states_start_on_others() {
    let player = near();
    let (mut sim, _) = herd_near(player);
    sim.tamed = Some(TamedHorse {
        id: 1,
        wild_uid: None,
        coat: game::horses::HorseCoat::Black,
        name: "Black horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, 0.0),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(sim.tame.states.is_empty(), "a tamed horse means no food and no new taming");
    assert!(sim.tame.approached.is_none());
}

#[test]
fn horse_tame_eating_horse_shows_graze() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { eat_timer: 6.0, ..Default::default() });
    post_step(&mut sim, player);
    let draw = sim.draws().into_iter().find(|d| d.key == id).expect("drawn");
    assert_eq!(draw.clip, "graze");
}

#[test]
fn horse_tame_herd_scare_costs_trust_once_and_skips_scared_now() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    sim.last_scared = vec![HERD];
    post_step(&mut sim, player);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3);
    post_step(&mut sim, player);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "a second scare in the window costs nothing");

    let (mut sim2, id2) = herd_near(player);
    sim2.tame.states.insert(id2, WildTameState { trust: 60.0, ..Default::default() });
    sim2.tame.scared_now.insert(id2);
    sim2.last_scared = vec![HERD];
    post_step(&mut sim2, player);
    assert!((trust(&sim2, id2) - 60.0).abs() < 1e-3, "a horse the taming rules already cut is skipped");
}
