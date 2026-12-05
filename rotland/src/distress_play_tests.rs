//! Tests for the Radio Distress wiring (R60-06): save, dawn sync, accept text, NPC routes.

use std::sync::Arc;

use game::guild::RecruitRole;
use game::rescue::{RescueConfig, RescueState};
use game::rescue_place::RescueSpot;
use game::ItemRegistry;
use glam::Vec3;
use rotland_ui::camp_ui::{CampScreen, JobTab};

use crate::app::frame_ui::job_view::{distress_info, distress_names};
use crate::app::test_flags::job_apply::apply_job_demo;
use crate::camp::Camp;
use crate::distress_play::{route_for_role, sync};

fn camp() -> Camp {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    Camp::new(7, items).unwrap()
}

fn spot(i: usize) -> RescueSpot {
    RescueSpot {
        id: format!("spot_{i}"),
        poi_id: "house_small".into(),
        building_id: format!("building_{i}"),
        name: format!("Survivor {i}"),
        role: RecruitRole::Fighter,
        level: 1,
        daily_wage: 0,
        max_health: 100,
        position: Vec3::new(i as f32, 0.0, 2.0),
        yaw: 0.0,
    }
}

/// A rescue state with `n` unrescued spots.
fn rescue_with(n: usize) -> RescueState {
    let config = RescueConfig::from_repo().unwrap();
    RescueState::new(config, (0..n).map(spot).collect())
}

#[test]
fn job_wiring_camp_save_writes_distress_key() {
    let mut camp = camp();
    let rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    let first = camp.distress.offers()[0].id.clone();
    camp.accept_distress(&first);
    let mut sys = save::Systems::default();
    camp.save_into(&mut sys);
    let saved = sys.extra.get("distress").expect("distress key is written");
    assert_eq!(saved["accepted"][0]["id"].as_str(), Some(first.as_str()));
}

#[test]
fn job_wiring_old_save_without_distress_key_loads_empty() {
    let mut saved = camp();
    let rescue = rescue_with(4);
    sync(&mut saved, Some(&rescue), true, 1);
    let first = saved.distress.offers()[0].id.clone();
    saved.accept_distress(&first);
    let mut sys = save::Systems::default();
    saved.save_into(&mut sys);
    sys.extra.remove("distress");
    assert!(sys.extra.contains_key("bounties") && sys.extra.contains_key("guild"));
    let mut loaded = camp();
    let warnings = loaded.load_from(&sys);
    assert!(warnings.is_empty());
    assert!(loaded.distress.offers().is_empty());
    assert!(loaded.distress.accepted().is_empty());
    assert_eq!(loaded.bounties.to_save(), saved.bounties.to_save());
}

#[test]
fn job_wiring_damaged_distress_is_reset_with_warning() {
    let mut sys = save::Systems::default();
    sys.extra.insert("distress".into(), serde_json::json!("broken"));
    let mut loaded = camp();
    let warnings = loaded.load_from(&sys);
    assert!(warnings.iter().any(|w| w == "Radio call data was damaged and was reset"));
    assert!(loaded.distress.offers().is_empty());
    assert!(loaded.distress.accepted().is_empty());
}

#[test]
fn job_wiring_sync_refreshes_on_morning_only_when_offers_missing_or_morning() {
    let mut camp = camp();
    let rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    assert_eq!(camp.distress.offers().len(), 3, "empty list refills at once");
    let first = camp.distress.offers()[0].id.clone();
    camp.accept_distress(&first);
    assert_eq!(camp.distress.offers().len(), 2);
    // Not a morning, and offers are still listed: no refill
    sync(&mut camp, Some(&rescue), false, 2);
    assert_eq!(camp.distress.offers().len(), 2);
    // A morning refills from the spots that are not accepted
    sync(&mut camp, Some(&rescue), true, 3);
    assert_eq!(camp.distress.offers().len(), 3);
    assert!(camp.distress.offers().iter().all(|o| o.id != first));
}

#[test]
fn job_wiring_sync_does_not_refill_when_every_offer_was_accepted() {
    let mut camp = camp();
    let rescue = rescue_with(3);
    sync(&mut camp, Some(&rescue), false, 1);
    let ids: Vec<String> = camp.distress.offers().iter().map(|o| o.id.clone()).collect();
    for id in &ids {
        camp.accept_distress(id);
    }
    assert_eq!(camp.distress.accepted().len(), 3);
    assert!(camp.distress.offers().is_empty());
    // Spots remain and the list is empty of offers, but accepted calls are listed: no refill
    sync(&mut camp, Some(&rescue), false, 2);
    assert!(camp.distress.offers().is_empty());
}

#[test]
fn job_wiring_sync_prunes_rescued_and_notices() {
    let mut camp = camp();
    let mut rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    let call = camp.distress.offers()[0].clone();
    camp.accept_distress(&call.id);
    rescue.restore_rescued(std::slice::from_ref(&call.id));
    let notices = sync(&mut camp, Some(&rescue), false, 2);
    assert_eq!(notices, vec![format!("Radio call answered: {}", call.name)]);
    assert!(camp.distress.accepted().is_empty());
    assert!(camp.distress.offers().iter().all(|o| o.id != call.id));
}

#[test]
fn job_wiring_accept_text_for_each_error() {
    let mut camp = camp();
    let rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    let offers: Vec<(String, String)> = camp.distress.offers().iter().map(|o| (o.id.clone(), o.name.clone())).collect();
    let (first_id, first_name) = &offers[0];
    assert_eq!(camp.accept_distress(first_id), format!("Radio call accepted: {first_name}"));
    assert_eq!(camp.accept_distress(first_id), "Already on your list");
    assert_eq!(camp.accept_distress("no_such_call"), "That call is gone");
    camp.accept_distress(&offers[1].0);
    camp.accept_distress(&offers[2].0);
    // A new morning offers the one spot left; the list is full, so it is refused
    sync(&mut camp, Some(&rescue), true, 2);
    let extra = camp.distress.offers()[0].id.clone();
    assert_eq!(camp.accept_distress(&extra), "You already have 3 radio calls");
}

#[test]
fn job_wiring_guild_role_routes_to_field_tab() {
    assert_eq!(route_for_role("guild"), Some((CampScreen::Bounties, JobTab::Field)));
    assert_eq!(route_for_role("bounty_board"), Some((CampScreen::Bounties, JobTab::Quick)));
    assert_eq!(route_for_role("trader"), None);
}

#[test]
fn job_wiring_info_rows_and_names_match_state() {
    let mut camp = camp();
    let rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    let accepted = camp.distress.offers()[0].clone();
    camp.accept_distress(&accepted.id);
    let info = distress_info(&camp.distress, camp.distress_config.max_accepted);
    assert_eq!(info.accepted, 1);
    assert_eq!(info.max_accepted, 3);
    // Two offers still listed, then the accepted call that is no longer offered
    assert_eq!(info.rows.len(), 3);
    let last = info.rows.last().expect("accepted row");
    assert!(last.accepted);
    assert_eq!(last.id, accepted.id);
    assert!(info.rows[..2].iter().all(|r| !r.accepted));
    assert_eq!(distress_names(&camp.distress), vec![accepted.name]);
}

#[test]
fn job_wiring_job_demo_accepts_first_offer_once() {
    let mut camp = camp();
    let rescue = rescue_with(4);
    sync(&mut camp, Some(&rescue), false, 1);
    apply_job_demo(&mut camp);
    assert_eq!(camp.distress.accepted().len(), 1);
    assert_eq!(camp.distress.offers().len(), 2);
    // Running it again on later frames changes nothing
    apply_job_demo(&mut camp);
    assert_eq!(camp.distress.accepted().len(), 1);
    assert_eq!(camp.distress.offers().len(), 2);
}
