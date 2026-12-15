use super::*;

fn cfg() -> EndgameConfig {
    EndgameConfig::from_repo().expect("data/endgame.json parses")
}

#[test]
fn rescue_needs_the_rescue_choice() {
    let c = cfg();
    let mut p = EndgameProgress::default();
    assert!(!ending_met("rescue", &c, &p));
    p.story_choice = Some("camp".into());
    assert!(!ending_met("rescue", &c, &p));
    p.story_choice = Some(c.rescue_choice.clone());
    assert!(ending_met("rescue", &c, &p));
}

#[test]
fn rebuild_needs_towns_and_max_tier() {
    let c = cfg();
    let mut p = EndgameProgress { towns_reclaimed: c.rebuild_towns, camp_tier: 1, camp_max_tier: 2, ..Default::default() };
    assert!(!ending_met("rebuild", &c, &p));
    p.camp_tier = 2;
    assert!(ending_met("rebuild", &c, &p));
    p.towns_reclaimed = c.rebuild_towns - 1;
    assert!(!ending_met("rebuild", &c, &p));
}

#[test]
fn purge_needs_all_nests_and_bosses() {
    let c = cfg();
    let mut p = EndgameProgress { nests_destroyed: 5, nests_total: 5, bosses_killed: c.purge_bosses - 1, ..Default::default() };
    assert!(!ending_met("purge", &c, &p));
    p.bosses_killed = c.purge_bosses;
    assert!(ending_met("purge", &c, &p));
    p.nests_destroyed = 4;
    assert!(!ending_met("purge", &c, &p));
}

#[test]
fn hollow_needs_the_heart_and_reports_once() {
    let c = cfg();
    let mut state = EndgameState::new();
    let p = EndgameProgress::default();
    assert!(!ending_met("hollow", &c, &p));
    assert!(state.update(&c, &p).is_empty());
    let p = EndgameProgress { reached_heart: true, ..Default::default() };
    assert!(ending_met("hollow", &c, &p));
    assert_eq!(state.update(&c, &p), vec!["hollow".to_string()]);
    assert!(state.update(&c, &p).is_empty());
}

#[test]
fn other_endings_ignore_the_heart() {
    let c = cfg();
    let p = EndgameProgress { reached_heart: true, ..Default::default() };
    assert!(!ending_met("rescue", &c, &p));
    assert!(!ending_met("rebuild", &c, &p));
    assert!(!ending_met("purge", &c, &p));
    assert_eq!(reached_endings(&c, &p), vec!["hollow".to_string()]);
}

#[test]
fn update_reports_each_ending_once() {
    let c = cfg();
    let mut state = EndgameState::new();
    let p = EndgameProgress { story_choice: Some(c.rescue_choice.clone()), ..Default::default() };
    assert_eq!(state.update(&c, &p), vec!["rescue".to_string()]);
    assert!(state.update(&c, &p).is_empty());
    assert!(state.is_reached("rescue"));
}

#[test]
fn rebuild_boon_gives_an_xp_percent_bonus() {
    let c = cfg();
    let rebuild = c.ending("rebuild").expect("rebuild ending");
    let boon = start_boon(&rebuild.boon);
    assert!(boon.xp_percent > 0.0);
    assert!(boon.items.is_empty());
    assert!(!boon.dog);
}

#[test]
fn legacy_offers_only_unlocked_boons() {
    let c = cfg();
    let mut legacy = Legacy::new();
    assert!(legacy.offers(&c).is_empty());
    assert!(legacy.unlock_for_ending(&c, "purge"));
    assert!(!legacy.unlock_for_ending(&c, "purge"));
    let offers = legacy.offers(&c);
    assert_eq!(offers.len(), 1);
    assert!(start_boon(offers[0]).dog);
}
