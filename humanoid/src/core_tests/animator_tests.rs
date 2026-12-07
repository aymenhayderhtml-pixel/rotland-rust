use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use engine::anim::Rig;

use crate::anim_config::{AnimConfig, ClipEventDef};
use crate::animator::HumanoidAnimator;
use crate::blend::{Locomotion, ACTION_FADE_IN, ACTION_FADE_OUT, BLEND_RATE};
use crate::clip_events::{ClipEvent, MAX_QUEUED_EVENTS};
use crate::full_body::FullBodyOptions;

use super::*;

#[test]
fn full_body_lifecycle_crossfade_and_stop() {
    let skel = make_skeleton();
    let rig = Rig::new(&skel);
    let clips = vec![
        rot_clip("idle", 1.0, 1, 0.0, 0.0),
        rot_clip("vault", 1.0, 3, FRAC_PI_4, FRAC_PI_2),
        rot_clip("climb", 1.0, 3, -FRAC_PI_2, -FRAC_PI_4),
    ];
    let mut anim = HumanoidAnimator::with_config(&skel, &clips, AnimConfig::default());
    let mut skin = vec![Mat4::IDENTITY; rig.joint_count()];

    // Missing clip returns false.
    assert!(!anim.play_full_body("missing_clip", FullBodyOptions::default()));
    assert!(!anim.is_full_body_active());

    // Fade in and finish automatically.
    let opts = FullBodyOptions { speed: 1.0, looping: false, hold_last: false, fade_in: 0.2, fade_out: 0.2 };
    assert!(anim.play_full_body("vault", opts));
    assert!(anim.is_full_body_active());
    anim.update(0.1, Locomotion::default());
    assert!((anim.full_body_progress() - 0.1).abs() < 1e-4);
    anim.update(0.4, Locomotion::default());
    assert!((anim.full_body_progress() - 0.5).abs() < 1e-4);
    anim.update(0.6, Locomotion::default());
    assert!(!anim.is_full_body_active());
    assert_eq!(anim.full_body_progress(), 0.0);

    // Hold last stays active at progress 1.0 until stopped.
    let hold_opts = FullBodyOptions { speed: 1.0, looping: false, hold_last: true, fade_in: 0.1, fade_out: 0.2 };
    assert!(anim.play_full_body("vault", hold_opts));
    anim.update(1.5, Locomotion::default());
    assert!(anim.is_full_body_active());
    assert!((anim.full_body_progress() - 1.0).abs() < 1e-4);

    // Crossfade from vault to climb blends smoothly between both clips.
    anim.write_skin(&rig, &mut skin);
    let vault_end = skin.clone();
    assert!(anim.play_full_body("climb", hold_opts));
    anim.update(0.05, Locomotion::default());
    anim.write_skin(&rig, &mut skin);
    assert!(!skin[3].abs_diff_eq(vault_end[3], 1e-3), "crossfade should move away from vault pose");

    // stop_full_body fades out over custom duration then clears.
    anim.stop_full_body(Some(0.2));
    anim.update(0.1, Locomotion::default());
    assert!(anim.is_full_body_active());
    anim.update(0.15, Locomotion::default());
    assert!(!anim.is_full_body_active());
}

#[test]
fn play_die_fades_in_and_reset_alive_clears() {
    let skel = make_skeleton();
    let rig = Rig::new(&skel);
    let clips = vec![
        rot_clip("idle", 1.0, 3, 0.0, 0.0),
        rot_clip("die", 1.0, 3, FRAC_PI_2, FRAC_PI_2),
    ];
    let mut anim = HumanoidAnimator::with_config(&skel, &clips, AnimConfig::default());
    let mut idle_skin = vec![Mat4::IDENTITY; rig.joint_count()];
    anim.write_skin(&rig, &mut idle_skin);

    anim.play_die();
    assert!(anim.is_dying());
    assert!(anim.is_full_body_active());

    // Immediately after play_die (t=0), weight is 0 so pose did not snap.
    let mut die_t0 = vec![Mat4::IDENTITY; rig.joint_count()];
    anim.write_skin(&rig, &mut die_t0);
    assert_skins_close(&die_t0, &idle_skin, 1e-4, "die t=0");

    // Halfway through dieFadeIn (0.075 / 0.15), pose is strictly between idle and die.
    anim.update(0.075, Locomotion::default());
    let mut die_mid = vec![Mat4::IDENTITY; rig.joint_count()];
    anim.write_skin(&rig, &mut die_mid);
    assert!(!die_mid[3].abs_diff_eq(idle_skin[3], 1e-3));

    // Past dieFadeIn, fully in die pose and holds last frame.
    anim.update(2.0, Locomotion::default());
    assert!(anim.is_dying());
    assert!((anim.full_body_progress() - 1.0).abs() < 1e-4);

    // reset_alive clears dying and restores normal animation.
    anim.reset_alive();
    assert!(!anim.is_dying());
    assert!(!anim.is_full_body_active());
    let mut alive_skin = vec![Mat4::IDENTITY; rig.joint_count()];
    anim.write_skin(&rig, &mut alive_skin);
    assert_skins_close(&alive_skin, &idle_skin, 1e-4, "reset_alive");
}

#[test]
fn clip_events_fire_once_handle_dt_speed_loops_lod_and_limit() {
    let skel = make_skeleton();
    let clips = vec![
        rot_clip("reload", 1.0, 6, 0.0, 0.5),
        rot_clip("climb", 1.0, 3, 0.0, 0.5),
    ];
    let mut cfg = AnimConfig::default();
    cfg.events.insert(
        "reload".into(),
        vec![
            ClipEventDef { name: "mag_out".into(), time: 0.3 },
            ClipEventDef { name: "mag_in".into(), time: 0.8 },
        ],
    );
    cfg.events.insert("climb".into(), vec![ClipEventDef { name: "step".into(), time: 0.5 }]);
    cfg.events.insert("ghost_clip".into(), vec![ClipEventDef { name: "never".into(), time: 0.1 }]);

    let mut anim = HumanoidAnimator::with_config(&skel, &clips, cfg);
    let mut out: Vec<ClipEvent> = Vec::new();

    // Once each with small steps.
    anim.play_action("reload", 1.0);
    for _ in 0..10 {
        anim.update(0.1, Locomotion::default());
    }
    anim.drain_events(&mut out);
    assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["mag_out", "mag_in"]);
    out.clear();

    // Large dt in one step fires both events in order.
    anim.play_action("reload", 1.0);
    anim.update(2.0, Locomotion::default());
    anim.drain_events(&mut out);
    assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["mag_out", "mag_in"]);
    out.clear();

    // Speed 2.0 reaches 0.8 clip-time in 0.4 real seconds.
    anim.play_action("reload", 2.0);
    anim.update(0.2, Locomotion::default());
    anim.drain_events(&mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].name, "mag_out");
    out.clear();
    anim.update(0.25, Locomotion::default());
    anim.drain_events(&mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].name, "mag_in");
    out.clear();

    // Looping full-body clip wraps 3 times in one large step.
    let loop_opts = FullBodyOptions { speed: 1.0, looping: true, hold_last: false, fade_in: 0.0, fade_out: 0.0 };
    assert!(anim.play_full_body("climb", loop_opts));
    anim.update(3.2, Locomotion::default());
    anim.drain_events(&mut out);
    assert_eq!(out.len(), 3);
    assert!(out.iter().all(|e| e.clip == "climb" && e.name == "step"));
    out.clear();
    anim.stop_full_body(Some(0.0));

    // LOD throttle preserves events when accumulated_dt fires.
    anim.set_update_interval(0.5);
    anim.play_action("reload", 1.0);
    anim.update(0.2, Locomotion::default());
    anim.update(0.2, Locomotion::default());
    anim.update(0.2, Locomotion::default()); // accumulated 0.6 >= 0.5 -> fires mag_out
    anim.drain_events(&mut out);
    assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["mag_out"]);
    out.clear();
    anim.set_update_interval(0.0);

    // Bounded buffer never exceeds MAX_QUEUED_EVENTS when undrained.
    assert!(anim.play_full_body("climb", loop_opts));
    for _ in 0..(MAX_QUEUED_EVENTS + 40) {
        anim.update(1.0, Locomotion::default());
    }
    anim.drain_events(&mut out);
    assert_eq!(out.len(), MAX_QUEUED_EVENTS);
}

#[test]
fn anim_config_defaults_json_and_repo_file() {
    let def = AnimConfig::default();
    assert_eq!(def.blend_rate, BLEND_RATE);
    assert_eq!(def.action_fade_in, ACTION_FADE_IN);
    assert_eq!(def.action_fade_out, ACTION_FADE_OUT);

    let from_empty = AnimConfig::from_json("{}").expect("empty JSON should use defaults");
    assert_eq!(from_empty, def);
    assert!(AnimConfig::from_json("{not valid json").is_err());

    let path = paths::repo_path("data/animation.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let repo_cfg = AnimConfig::from_json(&text).expect("data/animation.json must parse");
    assert_eq!(repo_cfg, def);
}
