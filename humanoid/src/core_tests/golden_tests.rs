use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use engine::anim::Rig;

use crate::action::ActionState;
use crate::anim_config::AnimConfig;
use crate::animator::HumanoidAnimator;
use crate::blend::{
    blend_local_poses, sample_locomotion, tempo_for, Locomotion, BLEND_RATE, RUN_BLEND, UPPER_BONES,
};

use super::*;

#[derive(Default)]
struct LegacySim {
    blend_pos: f32,
    air: f32,
    crouch: f32,
    aim: f32,
    aim_target: f32,
    aim_clip: Option<String>,
    t_idle: f32,
    t_loco: f32,
    t_air: f32,
    t_crouch: f32,
    t_aim: f32,
    action: Option<ActionState>,
}

impl LegacySim {
    fn step(&mut self, dt: f32, loco: Locomotion) {
        let k = 1.0 - (-BLEND_RATE * dt).exp();
        self.blend_pos += (loco.speed.clamp(0.0, RUN_BLEND) - self.blend_pos) * k;
        self.air += ((if loco.on_floor { 0.0 } else { 1.0 }) - self.air) * k;
        self.crouch += ((if loco.crouching { 1.0 } else { 0.0 }) - self.crouch) * k;
        self.aim += (self.aim_target - self.aim) * k;
        let tempo = tempo_for(self.blend_pos);
        self.t_idle += dt;
        self.t_loco += dt * tempo;
        self.t_air += dt;
        self.t_crouch += dt;
        self.t_aim += dt;
        if let Some(a) = &mut self.action {
            a.time += dt;
            if a.is_finished() {
                self.action = None;
            }
        }
    }

    fn skin(&self, rig: &Rig, clips: &HashMap<String, Clip>, is_upper: &[bool]) -> Vec<Mat4> {
        let mut local = sample_locomotion(
            rig,
            clips.get("idle"),
            clips.get("walk"),
            clips.get("run"),
            self.blend_pos,
            self.t_idle,
            self.t_loco,
        );
        if self.air > 0.001 && let Some(c) = clips.get("jump") {
            let p = rig.local_pose(c, self.t_air);
            blend_local_poses(&mut local, &p, self.air, None);
        }
        if self.crouch > 0.001 && let Some(c) = clips.get("crouch") {
            let p = rig.local_pose(c, self.t_crouch);
            blend_local_poses(&mut local, &p, self.crouch, None);
        }
        if self.aim > 0.001
            && let Some(name) = &self.aim_clip
            && let Some(c) = clips.get(name)
        {
            let p = rig.local_pose(c, self.t_aim);
            blend_local_poses(&mut local, &p, self.aim, Some(is_upper));
        }
        if let Some(a) = &self.action {
            let w = a.weight();
            if w > 0.001 && let Some(c) = clips.get(&a.clip_name) {
                let p = rig.local_pose(c, a.time * a.speed);
                blend_local_poses(&mut local, &p, w, Some(is_upper));
            }
        }
        let mut out = vec![Mat4::IDENTITY; rig.joint_count()];
        rig.skin(&local, &mut out);
        out
    }
}

#[test]
fn golden_pipeline_matches_legacy_math() {
    let skel = make_skeleton();
    let rig = Rig::new(&skel);
    let clips = vec![
        rot_clip("idle", 1.0, 1, 0.0, 0.2),
        rot_clip("walk", 1.0, 2, 0.0, FRAC_PI_4),
        rot_clip("run", 0.8, 2, 0.1, FRAC_PI_2),
        rot_clip("jump", 0.6, 1, 0.2, 0.6),
        rot_clip("crouch", 1.0, 1, -0.3, -0.3),
        rot_clip("aim_rifle", 1.0, 4, 0.4, 0.4),
        rot_clip("reload", 0.8, 6, 0.0, FRAC_PI_2),
    ];
    let clip_map: HashMap<String, Clip> = clips.iter().map(|c| (c.name.clone(), c.clone())).collect();
    let is_upper: Vec<bool> = skel.joints.iter().map(|j| UPPER_BONES.contains(&j.name.as_str())).collect();

    let mut anim = HumanoidAnimator::with_config(&skel, &clips, AnimConfig::default());
    let mut legacy = LegacySim::default();
    let mut skin_new = vec![Mat4::IDENTITY; rig.joint_count()];

    let scenarios = [
        ("idle", Locomotion { speed: 0.0, on_floor: true, crouching: false }, None, false),
        ("walk", Locomotion { speed: 3.5, on_floor: true, crouching: false }, None, false),
        ("run", Locomotion { speed: 6.5, on_floor: true, crouching: false }, None, false),
        ("air", Locomotion { speed: 4.0, on_floor: false, crouching: false }, None, false),
        ("crouch_aim", Locomotion { speed: 2.0, on_floor: true, crouching: true }, Some("aim_rifle"), false),
        ("action", Locomotion { speed: 4.5, on_floor: true, crouching: false }, Some("aim_rifle"), true),
    ];

    for (label, loco, aim, trigger_action) in scenarios {
        anim.set_aim_pose(aim);
        if let Some(n) = aim {
            legacy.aim_clip = Some(n.into());
            legacy.aim_target = 1.0;
        } else {
            legacy.aim_target = 0.0;
        }
        if trigger_action {
            anim.play_action("reload", 1.0);
            legacy.action = Some(ActionState::new("reload".into(), 0.8, 1.0));
        }
        for _ in 0..5 {
            anim.update(0.05, loco);
            legacy.step(0.05, loco);
            anim.write_skin(&rig, &mut skin_new);
            let skin_old = legacy.skin(&rig, &clip_map, &is_upper);
            assert_skins_close(&skin_new, &skin_old, 1e-4, label);
        }
    }
}
