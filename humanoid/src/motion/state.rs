use super::*;

/// Smoothed directional movement, turn-in-place and lean controller.
#[derive(Clone, Debug)]
pub struct MotionState {
    pub(super) config: MotionConfig,
    pub(super) has_input: bool,
    pub(super) initialized: bool,
    pub(super) input_velocity: Vec3,
    pub(super) input_yaw: f32,
    pub(super) prev_yaw: f32,
    pub(super) prev_local_vel: Vec2,
    pub(super) recent_speed: f32,
    pub(super) weights: DirectionWeights,
    pub(super) turn_amount: f32,
    pub(super) lean_roll_deg: f32,
    pub(super) lean_pitch_deg: f32,
    pub(super) stop_settle: f32,
}

/// One frame's motion inputs and derived rates, shared by the `tick` helpers.
struct MotionSample {
    local_vel: Vec2,
    speed: f32,
    yaw_rate: f32,
    forward_accel: f32,
    snapped: bool,
    prev_speed: f32,
    prev_forward: f32,
}

impl Default for MotionState {
    fn default() -> Self {
        Self::new()
    }
}

impl MotionState {
    /// Creates an inactive motion state using the shared `data/motion.json` config.
    pub fn new() -> Self {
        Self::with_config(MotionConfig::load_shared().clone())
    }

    /// Creates an inactive motion state with an explicit config.
    pub fn with_config(config: MotionConfig) -> Self {
        Self {
            config,
            has_input: false,
            initialized: false,
            input_velocity: Vec3::ZERO,
            input_yaw: 0.0,
            prev_yaw: 0.0,
            prev_local_vel: Vec2::ZERO,
            recent_speed: 0.0,
            weights: DirectionWeights::default(),
            turn_amount: 0.0,
            lean_roll_deg: 0.0,
            lean_pitch_deg: 0.0,
            stop_settle: 0.0,
        }
    }

    /// Call once per rendered frame. Until this is called the state has no effect.
    pub fn set_input(&mut self, velocity: Vec3, yaw: f32) {
        self.input_velocity = if velocity.is_finite() { velocity } else { Vec3::ZERO };
        self.input_yaw = if yaw.is_finite() { yaw } else { 0.0 };
        self.has_input = true;
    }

    /// Advances smoothed direction weights, leaning, stop settle and turn-in-place state.
    pub fn tick(&mut self, dt: f32, on_floor: bool) {
        if !self.has_input || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let sample = self.sample_motion(dt);
        self.update_weights(&sample, dt);
        self.update_turn(&sample, on_floor, dt);
        self.update_lean_roll(&sample, on_floor, dt);
        self.update_pitch_settle(&sample, on_floor, dt);
    }

    /// Reads this frame's velocity and turn rates, then stores them as previous state.
    fn sample_motion(&mut self, dt: f32) -> MotionSample {
        let local_vel = local_velocity(self.input_velocity, self.input_yaw);
        let speed = local_vel.length();

        let (yaw_rate, forward_accel, snapped) = if self.initialized {
            let dyaw = wrap_angle(self.input_yaw - self.prev_yaw);
            if dyaw.abs() > self.config.max_yaw_rate_rad * dt {
                (0.0, 0.0, true)
            } else {
                let yr = dyaw / dt;
                let accel = (local_vel.y - self.prev_local_vel.y) / dt;
                (yr, accel, false)
            }
        } else {
            self.initialized = true;
            self.recent_speed = speed;
            (0.0, 0.0, false)
        };

        let prev_speed = self.prev_local_vel.length();
        let prev_forward = self.prev_local_vel.y;
        self.prev_yaw = self.input_yaw;
        self.prev_local_vel = local_vel;

        MotionSample {
            local_vel,
            speed,
            yaw_rate,
            forward_accel,
            snapped,
            prev_speed,
            prev_forward,
        }
    }

    /// 1. Smoothed 4-way movement weights.
    fn update_weights(&mut self, sample: &MotionSample, dt: f32) {
        let target_weights = if sample.speed >= self.config.min_move_speed {
            direction_weights(sample.local_vel)
        } else {
            DirectionWeights::default()
        };
        let k_dir = exp_alpha(self.config.direction_rate, dt);
        self.weights.forward += (target_weights.forward - self.weights.forward) * k_dir;
        self.weights.back += (target_weights.back - self.weights.back) * k_dir;
        self.weights.left += (target_weights.left - self.weights.left) * k_dir;
        self.weights.right += (target_weights.right - self.weights.right) * k_dir;
    }

    /// 2. Turn in place: positive = turning left, negative = turning right.
    fn update_turn(&mut self, sample: &MotionSample, on_floor: bool, dt: f32) {
        let turn_thresh = self.config.turn_in_place_deg_per_sec.to_radians();
        let target_turn = if on_floor
            && !sample.snapped
            && sample.speed < self.config.min_move_speed
            && turn_thresh > 0.0
            && sample.yaw_rate.abs() >= turn_thresh
        {
            (sample.yaw_rate / (turn_thresh * TURN_FULL_RATE_MULT)).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let k_turn = exp_alpha(self.config.turn_step_rate, dt);
        self.turn_amount += (target_turn - self.turn_amount) * k_turn;
    }

    /// 3. Turn bank roll: positive = leaning left (into left turn), negative = leaning right.
    fn update_lean_roll(&mut self, sample: &MotionSample, on_floor: bool, dt: f32) {
        let move_factor = if sample.speed >= self.config.min_move_speed {
            (sample.speed / WALK_BLEND).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let target_roll = if on_floor && !sample.snapped {
            (sample.yaw_rate * move_factor * self.config.lean_per_rad_per_sec)
                .clamp(-self.config.lean_max_deg, self.config.lean_max_deg)
        } else {
            0.0
        };
        let k_lean = exp_alpha(self.config.lean_rate, dt);
        self.lean_roll_deg += (target_roll - self.lean_roll_deg) * k_lean;
    }

    /// 4. Acceleration pitch + stop settle overshoot (positive = forward, negative = back).
    fn update_pitch_settle(&mut self, sample: &MotionSample, on_floor: bool, dt: f32) {
        let just_stopped = on_floor
            && !sample.snapped
            && sample.prev_speed >= self.config.min_move_speed
            && sample.speed < self.config.min_move_speed;
        if just_stopped && sample.prev_speed > DIR_EPSILON {
            let forward_ratio = (sample.prev_forward / sample.prev_speed).clamp(-1.0, 1.0);
            let stop_speed = self.recent_speed.max(sample.prev_speed);
            let speed_ratio = (stop_speed / WALK_BLEND).clamp(0.0, 1.0);
            let max_settle = self.config.stop_settle_deg * E;
            self.stop_settle = (self.stop_settle + forward_ratio * speed_ratio * max_settle)
                .clamp(-max_settle, max_settle);
            self.recent_speed = 0.0;
        } else if sample.speed >= self.config.min_move_speed {
            let k_recent = exp_alpha(RECENT_SPEED_RATE, dt);
            self.recent_speed += (sample.speed - self.recent_speed) * k_recent;
        } else {
            self.recent_speed = 0.0;
        }
        if !on_floor {
            self.stop_settle = 0.0;
        }

        let target_pitch = if on_floor && !sample.snapped {
            (sample.forward_accel * self.config.accel_lean_per_mps2)
                .clamp(-self.config.accel_lean_deg, self.config.accel_lean_deg)
        } else {
            0.0
        };
        let decay = (-self.config.lean_rate * dt).exp();
        let rt = self.config.lean_rate * dt;
        self.lean_pitch_deg = target_pitch
            + (self.lean_pitch_deg - target_pitch) * decay
            + self.stop_settle * rt * decay;
        self.stop_settle *= decay;
    }

    /// Returns the smoothed 4-way movement weights.
    pub fn weights(&self) -> DirectionWeights {
        self.weights
    }

    /// Returns non-forward directional blend amount (0 when moving straight forward or idle).
    pub fn directional_amount(&self) -> f32 {
        (self.weights.back + self.weights.left + self.weights.right).clamp(0.0, 1.0)
    }

    /// Returns turn-in-place amount in `-1..=1` (positive = left, negative = right).
    pub fn turn_amount(&self) -> f32 {
        self.turn_amount
    }

    /// Returns turn bank lean in degrees (positive leans left, negative leans right).
    pub fn lean_roll_deg(&self) -> f32 {
        self.lean_roll_deg
    }

    /// Returns forward/back lean in degrees (positive leans forward, negative leans back).
    pub fn lean_pitch_deg(&self) -> f32 {
        self.lean_pitch_deg
    }

    /// Returns stride tempo correction for backward and sideways movement (1.0 for forward/idle).
    pub fn tempo_scale(&self) -> f32 {
        if !self.has_input {
            return 1.0;
        }
        let side = self.weights.left + self.weights.right;
        let scale = 1.0
            + (self.config.strafe_speed_scale - 1.0) * side
            + (self.config.back_speed_scale - 1.0) * self.weights.back;
        scale.max(MIN_TEMPO_SCALE)
    }
}
