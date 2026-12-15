//! Animator part: the advance functions of `HumanoidAnimator`.

use super::HumanoidAnimator;
use engine::anim::Rig;
use glam::Mat4;
use crate::blend::{locomotion_weights, sample_locomotion_into, LocomotionClips};
use crate::clip_events::EventSpan;
use crate::layers::LayerId;
use crate::mask::MaskId;
use crate::motion::MotionClips;
use crate::stance::StanceTable;

impl HumanoidAnimator {
    pub(super) fn advance_action(&mut self, step: f32) {
        let Some(act) = &mut self.action else {
            return;
        };
        let clip_dur = self.clips.get(&act.clip_name).map_or(0.0, |c| c.duration);
        let prev = act.time * act.speed;
        let just_started = act.time == 0.0;
        act.time += step;
        let next = act.time * act.speed;
        if step > 0.0 && clip_dur > 0.0 {
            let span = EventSpan { prev, next, duration: clip_dur, just_started };
            self.events.collect_non_looping(&act.clip_name, span, &mut self.event_queue);
        }
        if act.is_finished() {
            self.action = None;
            self.layers.get_mut(LayerId::Action).weight = 0.0;
            self.layers.set_clip(LayerId::Action, None);
        } else {
            self.layers.get_mut(LayerId::Action).weight = act.weight();
        }
    }

    /// Advances the posture weights and writes them into the existing layers.
    pub(super) fn advance_posture(&mut self, step: f32) {
        let armed = self.weapon_name.is_some();
        self.posture.tick(step);
        self.posture.apply(&mut self.layers, armed);
    }

    /// Moves the weapon stance layers. `aim_pose_held`: the Aim layer belongs to the saddle pose this frame.
    pub(super) fn advance_stance(&mut self, step: f32, aim_pose_held: bool) {
        let table = StanceTable::load_shared();
        let rates = (table.ready_rate(), table.aim_rate(), table.ik_rate());
        let is_melee_2h = self.action.as_ref().is_some_and(|a| a.clip_name == "melee_2h");
        let action_active = self.is_action_active() && !is_melee_2h;
        self.stance.tick(step, rates, action_active);

        self.layers.set_clip(LayerId::Stance, self.stance.ready_clip());
        let st = self.layers.get_mut(LayerId::Stance);
        st.mask = MaskId::Upper;
        st.weight = self.stance.ready_weight();
        st.target = st.weight;

        if let Some(aim_clip) = self.stance.aim_clip().filter(|_| !aim_pose_held) {
            self.layers.set_clip(LayerId::Aim, Some(aim_clip));
            let aim = self.layers.get_mut(LayerId::Aim);
            aim.mask = MaskId::Upper;
            aim.weight = self.stance.aim_weight();
            aim.target = aim.weight;
        }
    }

    pub(super) fn advance_full_body(&mut self, step: f32) {
        let Some(fb) = &mut self.full_body else {
            return;
        };
        let res = fb.advance(step);
        if step > 0.0 && res.duration > 0.0 {
            let span = EventSpan {
                prev: res.prev_time,
                next: res.raw_next_time,
                duration: res.duration,
                just_started: res.just_started,
            };
            if res.looping {
                self.events.collect_looping(fb.clip_name(), span, &mut self.event_queue);
            } else {
                self.events.collect_non_looping(fb.clip_name(), span, &mut self.event_queue);
            }
        }
        if res.finished {
            self.full_body = None;
            self.layers.get_mut(LayerId::FullBody).weight = 0.0;
            self.layers.set_clip(LayerId::FullBody, None);
        } else {
            self.layers.get_mut(LayerId::FullBody).weight = fb.weight();
        }
    }

    pub(super) fn recompute_skin(&mut self, rig: &Rig) {
        let n = rig.joint_count();
        if self.cached_skin.len() != n {
            self.cached_skin.resize(n, Mat4::IDENTITY);
        }
        if self.foot_globals.len() != n {
            self.foot_globals.resize(n, Mat4::IDENTITY);
        }
        self.pool.resize(n);

        if let Some(pose_name) = &self.held_pose
            && let Some(c) = self.clips.get(pose_name)
        {
            let pose = self.pool.get_mut(0);
            rig.local_pose_into(c, self.pose_time, pose);
            rig.skin(pose, &mut self.cached_skin);
            return;
        }

        // 1. Base locomotion
        {
            let (base, scratch) = self.pool.pair_mut(0, 1);
            sample_locomotion_into(
                rig,
                LocomotionClips {
                    idle: self.clips.get("idle"),
                    walk: self.clips.get("walk"),
                    run: self.clips.get("run"),
                },
                self.blend_pos,
                self.time_idle,
                self.layers.get(LayerId::Locomotion).time,
                base,
                scratch,
            );
        }
        // 1b. Side, backward and turning steps on the legs
        {
            let run_fraction = locomotion_weights(self.blend_pos).run;
            let time = self.layers.get(LayerId::Locomotion).time;
            let clips = MotionClips::from_map(&self.clips);
            let lower = self.masks.weights(MaskId::Lower);
            let (base, scratch) = self.pool.pair_mut(0, 1);
            self.motion.apply_legs(rig, &clips, time, run_fraction, lower, base, scratch);
        }
        // 2. Air -> 3. Crouch -> 4. Stance -> 5. Aim
        for id in [LayerId::Air, LayerId::Crouch, LayerId::Stance, LayerId::Aim] {
            self.apply_layer(rig, id);
        }
        // 5b. Wounded body language (limp legs, spine droop, hold side)
        {
            let (base, scratch) = self.pool.pair_mut(0, 1);
            self.wound.apply(rig, &self.clips, &self.masks, base, scratch);
        }
        // 6. Action or procedural swing
        self.apply_action_stage(rig);
        // 7. Additive layer
        self.apply_layer(rig, LayerId::Additive);
        // 7b. Aim pitch and recoil (before left-hand IK so off-hand follows the gun)
        if !self.ladder.is_on_ladder() && !self.car.is_seated() {
            self.aim.apply(&self.aim_joints, self.pool.get_mut(0), self.stance.aim_weight());
            self.motion.apply_lean(&self.motion_joints, self.pool.get_mut(0));
        }
        // 7c. Foot IK (before left-hand IK so off-hand follows when hips drop)
        if let Some(fj) = self.foot_joints {
            self.foot_ik.apply(
                &fj,
                &self.parents,
                &self.order,
                self.pool.get_mut(0),
                &mut self.foot_globals,
            );
        }
        // 8. Left-hand IK & procedural finger grip
        if !self.ladder.is_on_ladder() && !self.car.is_seated() {
            self.apply_ik_stage(rig);
            self.grip.apply(&self.grip_joints, self.pool.get_mut(0));
        }
        // 8b. Riding: both hands on the bike grips or the reins (V3.1 F1-HANDS)
        if let (Some(goals), Some(arms)) = (self.hand_goals, self.hand_arms) {
            crate::hand_goals::apply_hand_goals(
                &self.parents,
                &self.order,
                self.pool.get_mut(0),
                &arms,
                goals,
                &mut self.hand_globals,
            );
        } else if let (Some(stock), Some(off), Some(arms)) = (self.gun_stock, self.stance.off_hand_grip(), self.hand_arms)
            && !self.ladder.is_on_ladder()
            && !self.car.is_seated()
        {
            // 8c. Gun: right hand at the stock, left hand on the weapon's grip (F2-GUN)
            let hold = self.stance.hold();
            let gun = crate::hand_goals::GunPose { stock, hold_pos: hold.pos, hold_rot_deg: hold.rot_deg, off };
            crate::hand_goals::apply_gun_hands(
                &self.parents,
                &self.order,
                self.pool.get_mut(0),
                &arms,
                &gun,
                &mut self.hand_globals,
            );
        }
        // 9. Full-body override (including death fade)
        self.apply_full_body_stage(rig);
        // 10. Skin
        rig.skin(self.pool.get_mut(0), &mut self.cached_skin);
        self.read_hands();
    }

    /// Records where the hands are and where they should be, for the `pose` report.
    fn read_hands(&mut self) {
        let Some(arms) = self.hand_arms else {
            self.hands_actual = None;
            self.hands_rel = None;
            return;
        };
        crate::hand_goals::fill_globals(&self.parents, &self.order, self.pool.get_mut(0), &mut self.hand_globals);
        let actual = crate::hand_goals::hand_points(&arms, &self.hand_globals);
        self.hands_rel = self.hand_chest.map(|c| {
            let chest = self.hand_globals[c].transform_point3(glam::Vec3::ZERO);
            [actual[0] - chest, actual[1] - chest]
        });
        self.hands_goal = match (self.hand_goals, self.stance.off_hand_grip()) {
            (Some(g), _) => [Some(g.left), Some(g.right)],
            // Weapon: the right hand holds the socket; the left goes to the off-hand grip point
            (None, Some(off)) => {
                let hold = self.stance.hold();
                let socket = self.hand_globals[arms[1].hand]
                    * crate::weapon::weapon_hand_offset(hold.pos, hold.rot_deg);
                [Some(socket.transform_point3(off)), Some(self.gun_stock.unwrap_or(actual[1]))]
            }
            (None, None) => [None, None],
        };
        self.hands_actual = Some(actual);
    }
}
