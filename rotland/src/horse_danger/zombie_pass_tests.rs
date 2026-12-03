//! Tests for the zombie-vs-horse pass (R53-06). Pure: the rule and the apply step, no game world.

use super::*;

const DT: f32 = 0.5;

fn frame(horse_in_camp: bool, horse_active: bool) -> Frame {
    Frame {
        horse_xz: [0.0, 0.0],
        player_xz: [50.0, 0.0],
        horse_in_camp,
        horse_active,
        dt: DT,
    }
}

fn zombie(x: f32, z: f32) -> ZombieRead {
    ZombieRead {
        xz: [x, z],
        dead: false,
        attack_damage: 10.0,
        attack_cooldown: 1.0,
    }
}

fn decide_one(z: ZombieRead, f: &Frame) -> Decision {
    decide(&z, f, &DangerConfig::default(), &TargetConfig::default())
}

#[test]
fn horse_zombie_hits_outside_camp_zombie_goes_for_horse() {
    // 8 m from the horse, the player 50 m away: it walks to the horse, out of hit reach so no damage
    let d = decide_one(zombie(8.0, 0.0), &frame(false, true));
    assert_eq!(d.target, ZombieTarget::Horse);
    assert_eq!(d.damage, 0.0);
    assert!(d.near_horse);
}

#[test]
fn horse_zombie_hits_in_reach_takes_attack_rate() {
    // 1.5 m away, attack 10 per 1.0 s cooldown, dt 0.5 s: 5 damage this frame
    let d = decide_one(zombie(1.5, 0.0), &frame(false, true));
    assert_eq!(d.target, ZombieTarget::Horse);
    assert!((d.damage - 5.0).abs() < 1e-5, "damage was {}", d.damage);
}

#[test]
fn horse_zombie_hits_inside_camp_nothing_targets_or_hurts() {
    let d = decide_one(zombie(1.5, 0.0), &frame(true, true));
    assert_eq!(d.target, ZombieTarget::Player);
    assert_eq!(d.damage, 0.0);
    assert!(d.near_horse, "a zombie next to the horse in camp still blocks the flee-clear check");
}

#[test]
fn horse_zombie_hits_wild_or_dead_horse_is_not_hit() {
    // horse_active false covers both a wild horse (no owned horse) and a dead owned horse
    let d = decide_one(zombie(1.5, 0.0), &frame(false, false));
    assert_eq!(d.target, ZombieTarget::Player);
    assert_eq!(d.damage, 0.0);
    assert!(!d.near_horse);
}

#[test]
fn horse_zombie_hits_dead_zombie_does_nothing() {
    let mut z = zombie(1.5, 0.0);
    z.dead = true;
    let d = decide_one(z, &frame(false, true));
    assert_eq!(d.damage, 0.0);
    assert_eq!(d.target, ZombieTarget::Player);
}

#[test]
fn horse_zombie_hits_player_nearer_zombie_goes_for_player() {
    // Horse 5 m from the zombie, player 4 m from it: the player is nearer, so no lure, no hit
    let f = Frame {
        horse_xz: [5.0, 0.0],
        player_xz: [0.0, 4.0],
        ..frame(false, true)
    };
    let d = decide_one(zombie(0.0, 0.0), &f);
    assert_eq!(d.target, ZombieTarget::Player);
    assert_eq!(d.damage, 0.0);
}

#[test]
fn horse_zombie_hits_two_zombies_in_reach_sum() {
    let f = frame(false, true);
    let mut tally = Tally::default();
    tally.add(decide_one(zombie(1.0, 0.0), &f));
    tally.add(decide_one(zombie(0.0, 1.0), &f));
    assert!((tally.damage - 10.0).abs() < 1e-5, "sum was {}", tally.damage);
    assert!(!tally.clear, "two zombies within flee-clear distance: not clear");
}

#[test]
fn horse_zombie_hits_far_zombies_leave_the_horse_clear() {
    let f = frame(false, true);
    let mut tally = Tally::default();
    tally.add(decide_one(zombie(60.0, 0.0), &f));
    assert!(tally.clear, "a zombie 60 m away is beyond fleeClearM 40");
    assert_eq!(tally.damage, 0.0);
}

#[test]
fn horse_zombie_hits_apply_lowers_horse_health_once() {
    let dcfg = DangerConfig::default();
    let mut danger = HorseHealth::new(&dcfg);
    let before = danger.hp;
    let tally = Tally { damage: 5.0, clear: false };
    apply(&mut danger, &dcfg, &tally, false);
    assert!(danger.hp < before, "hp {} should drop below {}", danger.hp, before);
}

#[test]
fn horse_zombie_hits_no_damage_means_no_hit_call() {
    let dcfg = DangerConfig::default();
    let mut danger = HorseHealth::new(&dcfg);
    let before = danger.hp;
    let events = apply(&mut danger, &dcfg, &Tally::default(), false);
    assert!(events.is_empty());
    assert_eq!(danger.hp, before);
}
