//! guild recruit tests.

use crate::guild_tests_common::*;

#[test]
fn guild_recruit_hire_wage_leave() {
    let mut manager = GuildManager::from_repo(1).unwrap();
    let mut wallet = 100;

    // At rookie rank, max recruits is 1
    assert_eq!(manager.max_recruits(), 1);
    assert!(!manager.recruits().available().is_empty());

    let recruit_id = manager.recruits().available()[0].id.clone();
    let hire_cost = manager.recruits().available()[0].hire_cost;

    // Hire first recruit
    assert!(manager.hire_recruit(&recruit_id, &mut wallet).is_ok());
    assert_eq!(wallet, 100 - hire_cost as i32);
    assert_eq!(manager.recruits().hired().len(), 1);
    assert_eq!(manager.recruits().hired()[0].state, RecruitState::IdleAtCamp);

    // Trying to hire a second recruit exceeds slot limit (1 at Rookie)
    let second_id = manager.recruits().available()[0].id.clone();
    assert_eq!(
        manager.hire_recruit(&second_id, &mut wallet),
        Err(RecruitHireError::SlotsFull(1))
    );

    // Set order to follow and guard
    assert!(manager.set_recruit_order(&recruit_id, RecruitOrder::Follow).is_ok());
    assert_eq!(manager.recruits().hired()[0].state, RecruitState::FollowingPlayer);

    assert!(manager.set_recruit_order(&recruit_id, RecruitOrder::Guard).is_ok());
    assert_eq!(manager.recruits().hired()[0].state, RecruitState::GuardingCamp);

    assert!(manager.set_recruit_order(&recruit_id, RecruitOrder::Stay).is_ok());
    assert_eq!(manager.recruits().hired()[0].state, RecruitState::IdleAtCamp);

    // Damage recruit
    manager.recruits_mut().hired[0].take_damage(20);
    assert_eq!(manager.recruits().hired()[0].health, manager.recruits().hired()[0].max_health - 20);
    manager.recruits_mut().hired[0].heal(10);
    assert_eq!(manager.recruits().hired()[0].health, manager.recruits().hired()[0].max_health - 10);
}

#[test]
fn guild_recruit_death_and_dismiss() {
    let mut manager = GuildManager::from_repo(1).unwrap();
    let mut wallet = 500;

    let recruit_id = manager.recruits().available()[0].id.clone();
    manager.hire_recruit(&recruit_id, &mut wallet).unwrap();

    // Kill recruit
    manager.recruits_mut().hired[0].take_damage(999);
    assert!(!manager.recruits().hired()[0].is_alive());
    assert_eq!(manager.recruits().hired()[0].state, RecruitState::Dead);

    // Dead recruit cannot receive orders
    assert_eq!(
        manager.set_recruit_order(&recruit_id, RecruitOrder::Follow),
        Err(RecruitOrderError::RecruitDead)
    );

    // Dismiss recruit
    assert!(manager.dismiss_recruit(&recruit_id).is_ok());
    assert_eq!(manager.recruits().hired().len(), 0);
}
