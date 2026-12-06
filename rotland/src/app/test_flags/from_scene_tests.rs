//! Tests for the typed scene setup (R72): checks of each value and the mapping into `TestFlags`.

use super::from_scene::{apply_scene_setup, check_scene_setup};
use super::camp_night::CampNightFlag;
use super::squad_flags::PenAnimal;
use super::TestFlags;
use crate::scene::setup::SceneSetup;
use world::{BiomeId, TowerStyle};

fn setup(json: &str) -> SceneSetup {
    serde_json::from_str(json).expect("setup json")
}

#[test]
fn empty_setup_leaves_test_flags_at_default() {
    let s = SceneSetup::default();
    assert!(check_scene_setup(&s).is_ok());
    let mut flags = TestFlags::default();
    apply_scene_setup(&mut flags, &s);
    assert_eq!(flags, TestFlags::default());
}

#[test]
fn setup_maps_every_batch_one_field() {
    let s = setup(
        r#"{"biome":"Desert","town":"dusthollow","metro":"top","tower_style":"deco",
            "trailhead":2,"bridge":1,"river":0,"down_at":1.5,"team":3,
            "tp_rescue":true,"hold_e":true,"map":true,"travel":"camp",
            "horse":"hurt","horse_hp":35.0,"horse_weapon":"bat","horse_gait":"trot","horse_cam":"front"}"#,
    );
    assert!(check_scene_setup(&s).is_ok());
    let mut flags = TestFlags::default();
    apply_scene_setup(&mut flags, &s);
    assert_eq!(flags.biome, Some(BiomeId::Desert));
    assert_eq!(flags.town.as_deref(), Some("dusthollow"));
    assert_eq!(flags.metro.as_deref(), Some("top"));
    assert_eq!(flags.tower_style, Some(TowerStyle::Deco));
    assert_eq!((flags.trailhead, flags.bridge, flags.river), (Some(2), Some(1), Some(0)));
    assert_eq!(flags.down_at, Some(1.5));
    assert_eq!(flags.team, 3);
    assert!(flags.tp_rescue && flags.hold_e && flags.map);
    assert_eq!(flags.travel.as_deref(), Some("camp"));
    assert!(flags.horse.is_some());
    assert_eq!(flags.horse_hp, Some(35.0));
    assert!(flags.horse_weapon.is_some() && flags.horse_gait.is_some() && flags.horse_cam.is_some());
}

#[test]
fn setup_refuses_bad_values_with_a_reason() {
    let bad = [
        (r#"{"biome":"mars"}"#, "biome"),
        (r#"{"tower_style":"tall"}"#, "tower_style"),
        (r#"{"down_at":-2.0}"#, "down_at"),
        (r#"{"travel":"moon"}"#, "travel"),
        (r#"{"horse":"bogus"}"#, "horse"),
        (r#"{"horse_gait":"run","horse":"gaits"}"#, "horse_gait"),
        (r#"{"horse_cam":"back"}"#, "needs setup.horse"),
        (r#"{"horse":"hurt","horse_hp":150.0}"#, "horse_hp"),
        (r#"{"boat":"motorboat"}"#, "boat"),
    ];
    for (json, word) in bad {
        let err = check_scene_setup(&setup(json)).expect_err(json);
        assert!(err.contains(word), "{json}: {err}");
    }
}

#[test]
fn unknown_setup_key_is_a_read_error() {
    assert!(serde_json::from_str::<SceneSetup>(r#"{"bioem":"desert"}"#).is_err());
}

#[test]
fn setup_maps_every_batch_two_field() {
    let s = setup(
        r#"{"hit_feel":"horde20","broken_loop":"bounty","broken_loop_wood":3,"camp_pose":"overview",
            "camp_night":"breach","wall_hp":0.3,"spawn_zombie":"Stalker","pen_run":"dog",
            "downed_recruit":true,"horse_hp_frac":0.4,"dog_hp_frac":0.5}"#,
    );
    assert!(check_scene_setup(&s).is_ok());
    let mut flags = TestFlags::default();
    apply_scene_setup(&mut flags, &s);
    assert!(flags.hit_feel.is_some() && flags.broken_loop.is_some() && flags.camp_pose.is_some());
    assert_eq!(flags.broken_loop_wood, Some(3));
    assert_eq!(flags.camp_night, Some(CampNightFlag::Breach));
    assert_eq!(flags.wall_hp_frac, Some(0.3));
    assert!(flags.camp_night_run.is_some());
    assert_eq!(flags.spawn_zombie.as_deref(), Some("stalker"));
    assert_eq!(flags.pen_run, Some(PenAnimal::Dog));
    assert!(flags.pen_run_state.is_some());
    assert!(flags.downed_recruit);
    assert_eq!(flags.horse_hp_frac, Some(0.4));
    assert_eq!(flags.dog_hp_frac, Some(0.5));
}

#[test]
fn setup_refuses_bad_batch_two_values() {
    let bad = [
        (r#"{"hit_feel":"tickle"}"#, "hit_feel"),
        (r#"{"broken_loop":"gold"}"#, "broken_loop"),
        (r#"{"camp_pose":"roof"}"#, "camp_pose"),
        (r#"{"camp_night":"party"}"#, "camp_night"),
        (r#"{"wall_hp":1.5}"#, "wall_hp"),
        (r#"{"pen_run":"cat"}"#, "pen_run"),
        (r#"{"dog_hp_frac":2.0}"#, "dog_hp_frac"),
    ];
    for (json, word) in bad {
        let err = check_scene_setup(&setup(json)).expect_err(json);
        assert!(err.contains(word), "{json}: {err}");
    }
}

#[test]
fn setup_maps_every_batch_three_field() {
    let s = setup(
        r#"{"gunsmith":"upgrade","gunsmith_town":"Frostmere","wear":{"weapon":"Pistol","condition":0.35},
            "mods":{"weapon":"rifle","mods":["scope_4x","suppressor"]},"nvg":true,"storage":"car",
            "noise_demo":true,"job_tab":"radio","job_demo":true,"graphics":"low"}"#,
    );
    assert!(check_scene_setup(&s).is_ok());
    let mut flags = TestFlags::default();
    apply_scene_setup(&mut flags, &s);
    assert!(flags.gunsmith.is_some());
    assert_eq!(flags.gunsmith_town.as_deref(), Some("frostmere"));
    assert_eq!(flags.wear, Some(("pistol".to_string(), 0.35)));
    assert_eq!(
        flags.mods,
        Some(("rifle".to_string(), vec!["scope_4x".to_string(), "suppressor".to_string()]))
    );
    assert!(flags.nvg && flags.noise_demo && flags.job_demo);
    assert!(flags.storage.is_some() && flags.job_tab.is_some() && flags.graphics.is_some());
}

#[test]
fn setup_refuses_bad_batch_three_values() {
    let bad = [
        (r#"{"gunsmith":"haggle"}"#, "gunsmith"),
        (r#"{"storage":"horse"}"#, "storage"),
        (r#"{"job_tab":"nope"}"#, "job_tab"),
        (r#"{"graphics":"ultra"}"#, "graphics"),
        (r#"{"mods":{"weapon":"rifle","mods":[]}}"#, "mods"),
        (r#"{"mega_herd":"flying"}"#, "mega_herd"),
    ];
    for (json, word) in bad {
        let err = check_scene_setup(&setup(json)).expect_err(json);
        assert!(err.contains(word), "{json}: {err}");
    }
}

#[test]
fn setup_maps_mega_herd() {
    let s = setup(r#"{"mega_herd":"Approaching"}"#);
    assert!(check_scene_setup(&s).is_ok());
    let mut flags = TestFlags::default();
    apply_scene_setup(&mut flags, &s);
    assert_eq!(flags.mega_herd.as_deref(), Some("approaching"));
}
