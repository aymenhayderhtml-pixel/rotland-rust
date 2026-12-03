//! Animator part: the actions functions of `HumanoidAnimator`.

use super::HumanoidAnimator;
use crate::action::ActionState;
use crate::action_anim::{ActionAnimCommand, ActionCue};
use crate::airborne::{LandingKind, landing_clip};
use crate::clip_events::ClipEvent;
use crate::foot_ik::FootIkState;
use crate::full_body::{FullBodyOptions, FullBodyState};
use crate::layers::{LayerId, LayerStack};
use crate::mask::MaskId;
use crate::car_anim::{car_event_clip, CarEvent};
use crate::ladder_anim::{is_ladder_clip, ladder_event_clip, LadderEvent};
use crate::swim::SWIM_CLIMB_OUT_CLIP;

impl HumanoidAnimator {
    /// Starts a one-shot action on the upper body.
    pub fn play_action(&mut self, clip_name: &str, speed: f32) {
        if let Some(clip) = self.clips.get(clip_name) {
            self.action = Some(ActionState::with_fades(
                clip_name.to_string(),
                clip.duration,
                speed,
                self.config.action_fade_in,
                self.config.action_fade_out,
            ));
            self.layers.set_clip(LayerId::Action, Some(clip_name));
            self.layers.get_mut(LayerId::Action).weight = 0.0;
            self.dirty = true;
        }
    }

    /// Starts the body animation for something the player just did.
    pub fn play_cue(&mut self, cue: ActionCue) {
        let blocked = self.dying
            || self.held_pose.is_some()
            || self.car.is_seated()
            || self.ladder.is_on_ladder()
            || self.swim.is_swimming();
        match self.action_anim.play_cue(cue, blocked) {
            ActionAnimCommand::None => {}
            ActionAnimCommand::StartFullBody { cue, opts } => {
                if let Some(clip) = self.action_anim.clip_name(cue) {
                    self.play_full_body(clip, opts);
                }
            }
            ActionAnimCommand::StopFullBody { fade_out } => {
                self.stop_full_body(Some(fade_out));
            }
        }
        self.dirty = true;
    }

    /// Sets the upper-body clip on the Aim layer for this frame (the rider's saddle aim or swing, R53-11).
    /// The held weapon's stance does not overwrite it during the next update.
    pub fn set_aim_pose(&mut self, clip_name: Option<&str>) {
        self.aim_pose_held = true;
        self.aim_pose_on = clip_name.is_some();
        let aim = self.layers.get_mut(LayerId::Aim);
        aim.mask = MaskId::Upper;
        if let Some(name) = clip_name {
            self.layers.set_clip(LayerId::Aim, Some(name));
            self.layers.get_mut(LayerId::Aim).target = 1.0;
        } else {
            self.layers.get_mut(LayerId::Aim).target = 0.0;
        }
        self.dirty = true;
    }

    /// Plays a full-body clip above all other layers; returns `false` if the clip does not exist.
    pub fn play_full_body(&mut self, clip: &str, opts: FullBodyOptions) -> bool {
        let Some(c) = self.clips.get(clip) else {
            return false;
        };
        let duration = c.duration;
        let prev = self.full_body.take();
        let state = FullBodyState::start(clip.to_owned(), duration, opts, prev);
        self.layers.set_clip(LayerId::FullBody, Some(clip));
        self.layers.get_mut(LayerId::FullBody).mask = MaskId::Full;
        self.layers.get_mut(LayerId::FullBody).weight = state.weight();
        self.full_body = Some(state);
        self.dirty = true;
        true
    }

    /// Starts the landing clip for `kind` unless dying, held or already in another full-body clip.
    pub(super) fn start_landing(&mut self, kind: LandingKind) {
        if self.dying || self.held_pose.is_some() || self.full_body.is_some() {
            return;
        }
        let (fade_in, fade_out) = self.air.landing_fades();
        let opts = FullBodyOptions { speed: 1.0, looping: false, hold_last: false, fade_in, fade_out };
        if !self.play_full_body(landing_clip(kind), opts) {
            return;
        }
        // A soft landing only keys legs and hips, so keep the weapon arms on the stance.
        let mask = if kind == LandingKind::Soft { MaskId::Lower } else { MaskId::Full };
        self.layers.get_mut(LayerId::FullBody).mask = mask;
    }

    /// Plays the climb-out clip once on leaving deep water unless dying, held or busy.
    pub(super) fn start_climb_out(&mut self) {
        if self.dying || self.held_pose.is_some() || self.full_body.is_some() {
            return;
        }
        let speed = self
            .clips
            .get(SWIM_CLIMB_OUT_CLIP)
            .map_or(1.0, |c| self.swim.climb_out_speed(c.duration));
        let (fade_in, fade_out) = self.swim.climb_out_fades();
        let opts = FullBodyOptions { speed, looping: false, hold_last: false, fade_in, fade_out };
        self.play_full_body(SWIM_CLIMB_OUT_CLIP, opts);
    }

    /// Plays a ladder enter/exit clip unless dying, held or blocked by a non-ladder override.
    pub(super) fn start_ladder_event(&mut self, event: LadderEvent) {
        if self.dying || self.held_pose.is_some() {
            return;
        }
        if let Some(fb) = &self.full_body
            && !is_ladder_clip(fb.clip_name())
        {
            return;
        }
        let clip_name = ladder_event_clip(event);
        let Some(duration) = self.clips.get(clip_name).map(|c| c.duration) else {
            return;
        };
        let speed = self.ladder.event_speed(event, duration);
        let fade = self.ladder.fade();
        let opts = FullBodyOptions {
            speed,
            looping: false,
            hold_last: false,
            fade_in: fade,
            fade_out: fade,
        };
        self.play_full_body(clip_name, opts);
    }

    /// Plays the car exit or thrown-out clip once unless dying or in a held pose.
    pub(super) fn start_car_event(&mut self, event: CarEvent) {
        if self.dying || self.held_pose.is_some() {
            return;
        }
        let fade = self.car.event_fade(event);
        let opts = FullBodyOptions {
            speed: 1.0, // new: DECISIONS 2026-11-24
            looping: false,
            hold_last: false,
            fade_in: fade,
            fade_out: fade,
        };
        self.play_full_body(car_event_clip(event), opts);
    }

    /// Smoothly stops the active full-body clip using `fade_out` (or the clip's configured default).
    pub fn stop_full_body(&mut self, fade_out: Option<f32>) {
        if let Some(fb) = &mut self.full_body {
            if fb.begin_stop(fade_out) {
                self.full_body = None;
                self.layers.get_mut(LayerId::FullBody).weight = 0.0;
                self.layers.set_clip(LayerId::FullBody, None);
            }
            self.dirty = true;
        }
    }

    pub fn is_full_body_active(&self) -> bool { self.full_body.is_some() }

    pub fn full_body_progress(&self) -> f32 {
        self.full_body.as_ref().map_or(0.0, FullBodyState::progress)
    }

    /// Moves all queued animation events into `out`.
    pub fn drain_events(&mut self, out: &mut Vec<ClipEvent>) {
        self.event_queue.drain_into(out);
    }

    pub fn play_die(&mut self) {
        self.play_die_clip("die", 1.0); // new: DECISIONS 2026-11-23
    }

    /// Plays `clip` once and holds the final frame until `reset_alive`; falls back to `"die"`.
    pub fn play_die_clip(&mut self, clip: &str, speed: f32) {
        self.dying = true;
        let resolved = if self.clips.contains_key(clip) { clip } else { "die" };
        let opts = FullBodyOptions {
            speed,
            looping: false,
            hold_last: true,
            fade_in: self.config.die_fade_in, // data: animation.json dieFadeIn
            fade_out: 0.0, // new: DECISIONS 2026-11-23
        };
        if self.play_full_body(resolved, opts) {
            self.death_clip = Some(resolved.to_string());
        }
        self.dirty = true;
    }

    pub fn reset_alive(&mut self) {
        let death_clip = self.death_clip.take();
        self.dying = false;
        if let Some(name) = death_clip
            && self.full_body.as_ref().is_some_and(|fb| fb.clip_name() == name)
        {
            self.full_body = None;
            self.layers.get_mut(LayerId::FullBody).weight = 0.0;
            self.layers.set_clip(LayerId::FullBody, None);
        }
        self.dirty = true;
    }

    pub fn hold_pose(&mut self, clip_name: &str) {
        if self.held_pose.as_deref() != Some(clip_name) {
            self.held_pose = Some(clip_name.to_string());
        }
        self.pose_time = 0.0;
        self.dirty = true;
    }

    pub fn release_pose(&mut self) { self.held_pose = None; self.dirty = true; }

    pub fn is_action_active(&self) -> bool { self.action.as_ref().is_some_and(|a| !a.is_finished()) }

    /// True while the character is aiming the equipped weapon (set by `set_aiming`).
    pub fn is_aiming(&self) -> bool { self.stance.is_aiming() }

    pub fn current_action(&self) -> Option<&str> { self.action.as_ref().map(|a| a.clip_name.as_str()) }

    pub fn action_state(&self) -> Option<&ActionState> { self.action.as_ref() }

    pub fn is_dying(&self) -> bool { self.dying }

    pub fn layers(&self) -> &LayerStack { &self.layers }

    pub fn layers_mut(&mut self) -> &mut LayerStack { self.dirty = true; &mut self.layers }

    pub fn foot_ik_mut(&mut self) -> &mut FootIkState { self.dirty = true; &mut self.foot_ik }
}
