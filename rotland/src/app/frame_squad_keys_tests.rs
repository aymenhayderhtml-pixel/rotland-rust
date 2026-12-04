//! R59-07: squad key planning (the pure rule) and its HUD text.

use super::{plan_squad_order, SquadMember};
use game::guild::companion::order_keys::order_message;
use game::guild::companion::CompanionConfig;
use game::guild::RecruitOrder;
use glam::Vec3;

fn cfg() -> CompanionConfig {
    CompanionConfig::from_repo().expect("data/companions.json should load")
}

fn member(id: &str, order: RecruitOrder, x: f32) -> SquadMember {
    SquadMember {
        id: id.into(),
        order,
        pos: Vec3::new(x, 0.0, 0.0),
    }
}

#[test]
fn order_wiring_no_recruit_in_range_changes_nothing() {
    let members = [member("far", RecruitOrder::Follow, 100.0)];
    let plan = plan_squad_order(&members, Vec3::ZERO, &cfg());
    assert!(plan.changed.is_empty());
    assert_eq!(order_message(plan.order, 0), "No recruit nearby");
}

#[test]
fn order_wiring_follow_becomes_hold_for_every_nearby_recruit() {
    let members = [
        member("a", RecruitOrder::Follow, 3.0),
        member("b", RecruitOrder::Follow, 5.0),
        member("far", RecruitOrder::Follow, 80.0),
    ];
    let plan = plan_squad_order(&members, Vec3::ZERO, &cfg());
    assert_eq!(plan.order, RecruitOrder::Hold);
    assert_eq!(plan.changed, vec![0, 1]);
    assert_eq!(
        order_message(plan.order, plan.changed.len()),
        "Squad: Hold here (2 recruits)"
    );
}

#[test]
fn order_wiring_stay_and_guard_are_not_changed() {
    let members = [
        member("stay", RecruitOrder::Stay, 2.0),
        member("guard", RecruitOrder::Guard, 2.0),
        member("hold", RecruitOrder::Hold, 4.0),
    ];
    let plan = plan_squad_order(&members, Vec3::ZERO, &cfg());
    assert_eq!(plan.order, RecruitOrder::StayBack);
    assert_eq!(plan.changed, vec![2]);
}

#[test]
fn order_wiring_cycle_returns_to_follow_after_stay_back() {
    let members = [member("a", RecruitOrder::StayBack, 1.0)];
    let plan = plan_squad_order(&members, Vec3::ZERO, &cfg());
    assert_eq!(plan.order, RecruitOrder::Follow);
    assert_eq!(plan.changed, vec![0]);
}
