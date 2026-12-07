//! Animator part: the update functions of `HumanoidAnimator`.

use super::HumanoidAnimator;
use crate::action_anim::ActionAnimCommand;
use crate::airborne::AirState;
use crate::blend::{tempo_for, Locomotion, RUN_BLEND};
use crate::layers::LayerId;
use crate::ladder_anim::LADDER_CLIMB_CLIP;
use crate::wound_anim::WoundContext;
use super::{LAYER_EPSILON};

impl HumanoidAnimator {
    /// Advance blends, one-shots, full-body overrides, events and animation clocks by `dt` seconds.
    pub fn update(&mut self, dt: f32, locomotion: Locomotion) {
        if !dt.is_finite() || dt < 0.0 {
            return;
        }
        let Some(step) = self.take_step(dt) else {
            return;
        };

        self.dirty = true;
        if self.tick_held_or_dying(step) {
            return;
        }

        let k = 1.0 - (-self.config.blend_rate * step).exp();
        self.blend_pos += (locomotion.speed.clamp(0.0, RUN_BLEND) - self.blend_pos) * k;
        let (in_car, on_ladder) = self.update_mount(step, locomotion);
        self.advance_layers(step, locomotion, in_car, on_ladder);
        self.update_ik(step, locomotion, in_car, on_ladder);
    }

    /// Returns the step to advance by, or `None` while throttled.
    fn take_step(&mut self, dt: f32) -> Option<f32> {
        if self.update_interval > 0.0 {
            self.accumulated_dt += dt;
            if self.accumulated_dt < self.update_interval {
                return None;
            }
        }
        Some(if self.update_interval > 0.0 {
            let s = self.accumulated_dt;
            self.accumulated_dt = 0.0;
            s
        } else {
            dt
        })
    }

    /// Handles a held pose or death clip. Returns `true` when the frame is done.
    fn tick_held_or_dying(&mut self, step: f32) -> bool {
        if self.held_pose.is_some() {
            self.foot_ik.set_active(false);
            self.foot_ik.tick(step, self.blend_pos);
            self.pose_time += step;
            return true;
        }
        if self.dying {
            self.foot_ik.set_active(false);
            self.foot_ik.tick(step, self.blend_pos);
            self.wound.tick(step, WoundContext { dying: true, ..Default::default() });
            self.advance_full_body(step);
            return true;
        }
        false
    }

    /// Applies car, ladder, swim, incline and air layers. Returns `(in_car, on_ladder)`.
    fn update_mount(&mut self, step: f32, locomotion: Locomotion) -> (bool, bool) {
        let car_event = self.car.tick(step);
        let in_car = self.car.is_seated();
        let (on_ladder, ladder_event) = if in_car {
            (false, None)
        } else {
            self.car.release_layers(&mut self.layers);
            if let Some(event) = car_event {
                self.start_car_event(event);
            }
            let ev = self.ladder.tick(step);
            self.incline.tick(step);
            (self.ladder.is_on_ladder(), ev)
        };
        if in_car {
            self.ladder.release_air(&mut self.layers);
            self.swim.release_air(&mut self.layers);
            self.incline.release_air(&mut self.layers);
            self.air = AirState::new();
            self.car.apply_car(&mut self.layers);
            // The seat zeroes the Aim layer; a saddle upper-body pose (R53-11) is put back on top
            if self.aim_pose_held {
                self.layers.get_mut(LayerId::Aim).target = if self.aim_pose_on { 1.0 } else { 0.0 };
            }
        } else if on_ladder {
            self.swim.release_air(&mut self.layers);
            self.incline.release_air(&mut self.layers);
            self.air = AirState::new();
            let clip_len = self.clips.get(LADDER_CLIMB_CLIP).map_or(0.0, |c| c.duration);
            self.ladder.apply_ladder(&mut self.layers, clip_len);
            self.ladder.suppress_upper(&mut self.layers);
        } else {
            self.update_air(step, locomotion);
        }
        if let Some(event) = ladder_event {
            self.start_ladder_event(event);
        }
        (in_car, on_ladder)
    }

    /// Applies swim, incline and air layers when not in a car or on a ladder.
    fn update_air(&mut self, step: f32, locomotion: Locomotion) {
        self.ladder.release_air(&mut self.layers);
        let climb_out = self.swim.tick(step);
        if self.swim.is_swimming() {
            self.incline.release_air(&mut self.layers);
            self.swim.apply_swim(&mut self.layers);
        } else {
            let (air_target, air_clip, landing) = if self.air_driven {
                let landing = self.air.tick(step, locomotion.on_floor);
                (self.air.air_target(), self.air.air_clip().unwrap_or("jump"), landing)
            } else {
                (if locomotion.on_floor { 0.0 } else { 1.0 }, "jump", None)
            };
            let air_free = locomotion.on_floor && air_target <= LAYER_EPSILON;
            let posture_busy = locomotion.crouching
                || self.posture.crouch_walk_weight() > LAYER_EPSILON
                || self.posture.sprint_weight() > LAYER_EPSILON;
            if air_free && self.swim.wants_wade() {
                self.incline.release_air(&mut self.layers);
                self.swim.apply_wade(&mut self.layers);
            } else if air_free
                && self.full_body.is_none()
                && !posture_busy
                && self.incline.wants_incline()
            {
                self.swim.release_air(&mut self.layers);
                self.incline.apply_air(&mut self.layers);
            } else {
                self.swim.release_air(&mut self.layers);
                self.incline.release_air(&mut self.layers);
                let layer = self.layers.get_mut(LayerId::Air);
                layer.target = air_target;
                if self.air_driven && layer.clip.as_deref() != Some(air_clip) {
                    layer.clip = Some(air_clip.to_owned());
                    layer.time = 0.0;
                }
            }
            if let Some(kind) = landing {
                self.start_landing(kind);
            }
        }
        if climb_out {
            self.start_climb_out();
        }
    }

    /// Advances the layer stack, motion, action, stance, posture and full-body state.
    fn advance_layers(&mut self, step: f32, locomotion: Locomotion, in_car: bool, on_ladder: bool) {
        if !in_car {
            self.layers.get_mut(LayerId::Crouch).target =
                if !on_ladder && locomotion.crouching { 1.0 } else { 0.0 };
        }
        self.motion.tick(step, locomotion.on_floor && !on_ladder && !in_car);
        let tempo = tempo_for(self.blend_pos) * self.tempo_scale * self.motion.tempo_scale();
        self.layers.get_mut(LayerId::Locomotion).speed = tempo;
        self.layers.advance(step);
        self.time_idle += step;

        self.aim.tick(step);
        self.advance_action(step);
        if self.action_anim.is_driven() {
            let blocked = in_car || on_ladder || self.swim.is_swimming();
            if let ActionAnimCommand::StopFullBody { fade_out } =
                self.action_anim.tick(step, blocked)
            {
                self.stop_full_body(Some(fade_out));
            }
            if self.action.is_none() {
                self.action_anim.apply_upper(&mut self.layers);
            }
        }
        if !on_ladder && !in_car {
            let aim_pose_held = std::mem::take(&mut self.aim_pose_held);
            self.advance_stance(step, aim_pose_held);
            self.advance_posture(step);
        }
        self.advance_full_body(step);
    }

    /// Ticks wound, foot and grip IK for this step.
    fn update_ik(&mut self, step: f32, locomotion: Locomotion, in_car: bool, on_ladder: bool) {
        let using_arms = self.action.is_some()
            || self.action_anim.is_upper_active()
            || self.stance.aim_weight() > LAYER_EPSILON
            || self.two_handed
            || self.stance.off_hand_grip().is_some();
        self.wound.tick(
            step,
            WoundContext {
                speed: locomotion.speed,
                crouching: locomotion.crouching,
                sprinting: self.posture.sprint_weight() > LAYER_EPSILON,
                swimming: self.swim.is_swimming(),
                on_ladder,
                in_car,
                full_body: self.full_body.is_some(),
                using_arms,
                dying: false,
            },
        );
        if self.full_body.is_some()
            || self.posture.crouch_walk_weight() > LAYER_EPSILON
            || self.posture.sprint_weight() > LAYER_EPSILON
        {
            self.incline.release_air(&mut self.layers);
        }
        self.foot_ik.set_active(
            locomotion.on_floor
                && !in_car
                && !on_ladder
                && !self.swim.is_swimming()
                && self.full_body.is_none(),
        );
        self.foot_ik.tick(step, self.blend_pos);
        let is_swinging = self.action.as_ref().is_some_and(|a| a.clip_name == "melee_2h");
        let is_two_handed_active = self.two_handed
            || self.stance.off_hand_grip().is_some()
            || (self.weapon_name.is_none() && is_swinging);
        let left_holding = !in_car
            && !on_ladder
            && !self.swim.is_swimming()
            && !self.aim.is_reloading()
            && ((is_two_handed_active && is_swinging) || self.stance.left_ik_weight() > LAYER_EPSILON);
        self.grip.tick(step, left_holding);
    }
}
