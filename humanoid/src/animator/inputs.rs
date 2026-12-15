//! Animator part: the inputs functions of `HumanoidAnimator`.

use super::HumanoidAnimator;
use glam::Vec3;
use crate::grip::GripClass;
use crate::hand_goals::HandGoals;
use crate::layers::LayerId;
use crate::mask::MaskId;
use crate::stance::{HoldTransform, StanceTable};
use crate::wound_anim::WoundAnimState;

impl HumanoidAnimator {
    /// Sets where both hands go while riding (model space), or `None` for the normal arm poses (F1-HANDS).
    pub fn set_hand_goals(&mut self, goals: Option<HandGoals>) {
        if self.hand_goals != goals {
            self.hand_goals = goals;
            self.dirty = true;
        }
    }

    /// Each hand's `(actual, goal)` in model space for `pose`; `None` for a hand with no goal.
    pub fn hand_report(&self) -> [Option<(Vec3, Vec3)>; 2] {
        let Some(actual) = self.hands_actual else {
            return [None, None];
        };
        [0, 1].map(|i| self.hands_goal[i].map(|goal| (actual[i], goal)))
    }

    /// Each hand's position relative to the chest joint (metres, model space), for `pose`; `None` without arms.
    pub fn hand_rel_chest(&self) -> Option<[Vec3; 2]> {
        self.hands_rel
    }
    /// Sets the equipped weapon model name (e.g. "bat", "knife", "pistol").
    pub fn set_weapon(&mut self, weapon: Option<&str>) {
        let weapon_changed = self.weapon_name.as_deref() != weapon;
        let had_stance_aim = self.stance.aim_clip().is_some();
        let mut aim_class = None;
        if let Some(name) = weapon {
            if weapon_changed {
                self.weapon_name = Some(name.to_string());
            }
            self.two_handed = crate::weapon::is_two_handed(name);
            self.off_hand_grip = crate::weapon::off_hand_grip_for(name);
            let def = StanceTable::load_shared().for_weapon(name);
            aim_class = def.map(|d| d.class);
            self.gun_stock = aim_class.and_then(gun_class_key).and_then(|key| {
                crate::hand_goals::HandGripConfig::load_shared().gun_stock(key)
            });
            self.stance.set_weapon(def);
        } else {
            self.weapon_name = None;
            self.two_handed = false;
            self.off_hand_grip = None;
            self.gun_stock = None;
            self.stance.set_weapon(None);
        }
        if weapon_changed {
            if self.aim.is_reloading() {
                self.action = None;
                self.layers.get_mut(LayerId::Action).weight = 0.0;
                self.layers.set_clip(LayerId::Action, None);
            }
            self.aim.set_class(aim_class);
            let grip_class = aim_class
                .map(GripClass::from_stance)
                .unwrap_or_else(|| {
                    if self.weapon_name.is_some() {
                        if self.two_handed { GripClass::Melee2H } else { GripClass::Melee1H }
                    } else {
                        GripClass::None
                    }
                });
            self.grip.set_class(grip_class);
        }

        let next_ready = self.stance.ready_clip();
        let ready_changed = self.layers.get(LayerId::Stance).clip.as_deref() != next_ready;
        self.layers.set_clip(LayerId::Stance, next_ready);
        let st = self.layers.get_mut(LayerId::Stance);
        st.mask = MaskId::Upper;
        st.weight = self.stance.ready_weight();
        st.target = st.weight;
        if ready_changed {
            st.time = 0.0; // new: DECISIONS 2026-11-23
        }
        if had_stance_aim || self.stance.aim_clip().is_some() {
            self.layers.set_clip(LayerId::Aim, self.stance.aim_clip());
            let aim = self.layers.get_mut(LayerId::Aim);
            aim.mask = MaskId::Upper;
            aim.weight = self.stance.aim_weight();
            aim.target = aim.weight;
        }
        self.dirty = true;
    }

    /// Sets whether the character is aiming the currently equipped weapon.
    pub fn set_aiming(&mut self, aiming: bool) {
        self.stance.set_aiming(aiming);
        self.dirty = true;
    }

    /// Sets camera look pitch in radians (positive looks up).
    pub fn set_look_pitch(&mut self, radians: f32) {
        self.aim.set_look_pitch(radians);
        self.dirty = true;
    }

    /// Triggers weapon recoil kick for a fired shot.
    pub fn on_gun_fired(&mut self) {
        self.aim.fire();
        self.dirty = true;
    }

    /// Starts the active weapon class's reload clip scaled to last `seconds`.
    pub fn on_reload_started(&mut self, seconds: f32) {
        let clips = &self.clips;
        let started = self
            .aim
            .start_reload(seconds, |name| clips.get(name).map(|c| c.duration))
            .map(|(clip, speed)| (clip.to_owned(), speed));
        if let Some((clip, speed)) = started {
            self.play_action(&clip, speed);
        }
    }

    /// Returns the blended weapon hold transform when a stance is active, or `None` for legacy hold.
    pub fn weapon_hold(&self) -> Option<HoldTransform> {
        self.stance.ready_clip().map(|_| self.stance.hold())
    }

    pub fn is_two_handed(&self) -> bool { self.two_handed }

    pub fn off_hand_grip(&self) -> Option<Vec3> { self.off_hand_grip }

    /// The body's velocity and facing this frame, for side and backward steps and leaning.
    pub fn set_move_velocity(&mut self, velocity: Vec3, yaw: f32) {
        self.motion.set_input(velocity, yaw);
        self.air.set_velocity(velocity);
        self.action_anim.set_move_speed(velocity.x.hypot(velocity.z));
        self.air_driven = true;
        self.dirty = true;
    }

    /// Feeds crouch, sprint and stamina so the posture layers can react (third person only).
    pub fn set_posture(&mut self, speed: f32, crouching: bool, sprinting: bool, stamina_frac: f32) {
        self.posture.set_input(speed, crouching, sprinting, stamina_frac);
        self.dirty = true;
    }

    /// Feeds the player's health fraction (`0.0..=1.0`) for wounded body language.
    pub fn set_health(&mut self, frac: f32) {
        self.wound.set_health(frac);
        self.dirty = true;
    }

    /// Returns the current wound animation state (for inspection and tests).
    pub fn wound_state(&self) -> &WoundAnimState {
        &self.wound
    }

    /// Feeds lake depth, deep-water flag, horizontal speed and stamina.
    pub fn set_water(&mut self, depth: f32, swimming: bool, speed: f32, stamina_frac: f32) {
        self.swim.set_input(depth, swimming, speed, stamina_frac);
        self.dirty = true;
    }

    /// Feeds ladder climb activity, on-rungs flag and player height.
    pub fn set_ladder(&mut self, active: bool, on_rungs: bool, y: f32) {
        self.ladder.set_input(active, on_rungs, y);
        self.dirty = true;
    }

    /// Feeds world position and grounded flag for stairs and steep-slope leg blends.
    pub fn set_incline(&mut self, position: Vec3, on_floor: bool) {
        self.incline.set_input(position, on_floor);
        self.dirty = true;
    }

    /// Chooses the seated clip used while `set_car` is seated (R49-06b: `boat_row` in a boat).
    pub fn set_car_sit_clip(&mut self, clip: &'static str) {
        self.car.set_sit_clip(clip);
        self.dirty = true;
    }

    /// Feeds car driving state: seated flag, steer angle (rad) and flipped flag.
    pub fn set_car(&mut self, seated: bool, steer: f32, flipped: bool) {
        self.car.set_input(seated, steer, flipped);
        self.dirty = true;
    }

    pub fn set_update_interval(&mut self, interval: f32) {
        self.update_interval = interval.max(0.0);
        if self.update_interval == 0.0 {
            self.accumulated_dt = 0.0;
        }
    }

    pub fn update_interval(&self) -> f32 { self.update_interval }
}

/// The `hand_grips.json` key of a gun class (F2-GUN); melee and bows have no gun hold.
fn gun_class_key(class: crate::stance::StanceClass) -> Option<&'static str> {
    use crate::stance::StanceClass;
    match class {
        StanceClass::Pistol => Some("pistol"),
        StanceClass::Rifle => Some("rifle"),
        StanceClass::Shotgun => Some("shotgun"),
        _ => None,
    }
}
