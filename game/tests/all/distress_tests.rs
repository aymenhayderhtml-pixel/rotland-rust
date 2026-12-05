use game_camp::distress::{
    pick_offers, DistressAcceptError, DistressConfig, DistressState, TrackerConfig,
};
use serde_json::json;

type Spot = (String, String, [f32; 3]);

fn spots(n: usize) -> Vec<Spot> {
    (0..n)
        .map(|i| (format!("s{i}"), format!("Call {i}"), [i as f32, 0.0, 0.0]))
        .collect()
}

fn state(offer: usize, max: usize) -> DistressState {
    DistressState::new(DistressConfig {
        offer_count: offer,
        max_accepted: max,
    })
}

fn offer_ids(st: &DistressState) -> Vec<String> {
    st.offers().iter().map(|c| c.id.clone()).collect()
}

#[test]
fn distress_offers_are_capped_by_offer_count() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(5), 42, 1);
    assert_eq!(st.offers().len(), 3);
    let ids = offer_ids(&st);
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 3, "offers must not repeat: {ids:?}");
}

#[test]
fn distress_offers_skip_rescued_and_accepted() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(3), 42, 1);
    let first = offer_ids(&st)[0].clone();
    st.accept(&first).expect("first offer accepts");
    // s1 is rescued: the caller leaves it out of the spot list.
    let pool: Vec<Spot> = spots(5).into_iter().filter(|s| s.0 != "s1").collect();
    st.refresh_offers(&pool, 42, 2);
    let ids = offer_ids(&st);
    assert!(!ids.contains(&first), "accepted call must not be offered again");
    assert!(!ids.contains(&"s1".to_string()), "rescued spot must not be offered");
}

#[test]
fn distress_pick_is_stable_for_same_seed_and_day() {
    let s = spots(6);
    let first = pick_offers(&s, 3, 7, 2);
    assert_eq!(first, pick_offers(&s, 3, 7, 2));
    assert_eq!(first.len(), 3);
    assert!(
        (3..=12).any(|day| pick_offers(&s, 3, 7, day) != first),
        "a different day should change the order when spots outnumber offers"
    );
}

#[test]
fn distress_accept_respects_max_accepted() {
    let mut st = state(4, 3);
    st.refresh_offers(&spots(4), 42, 1);
    let ids = offer_ids(&st);
    assert!(st.accept(&ids[0]).is_ok());
    assert!(st.accept(&ids[1]).is_ok());
    assert!(st.accept(&ids[2]).is_ok());
    assert_eq!(st.accept(&ids[3]), Err(DistressAcceptError::Full));
    assert_eq!(st.accepted().len(), 3);
}

#[test]
fn distress_accept_rejects_unoffered_and_duplicate() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(5), 42, 1);
    let ids = offer_ids(&st);
    let unoffered = (0..5)
        .map(|i| format!("s{i}"))
        .find(|id| !ids.contains(id))
        .expect("5 spots, 3 offered");
    assert_eq!(st.accept(&unoffered), Err(DistressAcceptError::NotOffered));
    assert!(st.accept(&ids[0]).is_ok());
    assert_eq!(st.accept(&ids[0]), Err(DistressAcceptError::AlreadyAccepted));
}

#[test]
fn distress_abandon_returns_call_to_offers_at_refresh() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(3), 42, 1);
    let id = offer_ids(&st)[0].clone();
    st.accept(&id).expect("accepts");
    assert!(st.abandon(&id));
    assert!(!st.abandon(&id), "second abandon finds nothing");
    assert!(st.accepted().is_empty());
    assert!(!offer_ids(&st).contains(&id), "not offered right after abandon");
    st.refresh_offers(&spots(3), 42, 2);
    assert!(offer_ids(&st).contains(&id), "offered again at the next refresh");
}

#[test]
fn distress_prune_rescued_removes_accepted_and_offers() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(3), 42, 1);
    st.accept("s0").expect("s0 offered");
    st.accept("s1").expect("s1 offered");
    let rescued = |id: &str| id == "s0" || id == "s2";
    let gone = st.prune_rescued(&rescued);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].id, "s0");
    assert_eq!(st.accepted().len(), 1);
    assert_eq!(st.accepted()[0].id, "s1");
    assert!(!offer_ids(&st).contains(&"s0".to_string()));
    assert!(!offer_ids(&st).contains(&"s2".to_string()));
}

#[test]
fn distress_save_round_trips() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(4), 42, 1);
    st.accept(&offer_ids(&st)[0].clone()).expect("accepts");
    let saved = st.to_save();
    let mut back = state(3, 3);
    back.from_save(&saved).expect("loads");
    assert_eq!(back.offers(), st.offers());
    assert_eq!(back.accepted(), st.accepted());
}

#[test]
fn distress_old_save_without_key_loads_empty() {
    let mut st = state(3, 3);
    st.from_save(&json!({})).expect("empty object is fine");
    assert!(st.offers().is_empty());
    assert!(st.accepted().is_empty());
}

#[test]
fn distress_damaged_save_is_reset_not_panic() {
    let mut st = state(3, 3);
    st.refresh_offers(&spots(3), 42, 1);
    st.accept("s0").expect("accepts");
    assert!(st.from_save(&json!({"offers": "nope", "accepted": 5})).is_err());
    assert!(st.offers().is_empty());
    assert!(st.accepted().is_empty());
    assert!(st.from_save(&json!(42)).is_err());
    assert!(st.accepted().is_empty());
}

#[test]
fn distress_config_defaults_without_keys() {
    let cfg = DistressConfig::from_json("{}").expect("empty object loads");
    assert_eq!(cfg.offer_count, 3);
    assert_eq!(cfg.max_accepted, 3);
    let tracker = TrackerConfig::from_json("{}").expect("empty object loads");
    assert_eq!(tracker.max_rows, 4);
}

#[test]
fn distress_config_repo_file_loads() {
    let cfg = DistressConfig::from_repo().expect("data/jobs.json loads");
    assert_eq!(cfg.offer_count, 3);
    assert_eq!(cfg.max_accepted, 3);
    assert_eq!(TrackerConfig::from_repo().expect("loads").max_rows, 4);
}
