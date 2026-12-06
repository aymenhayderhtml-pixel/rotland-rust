use super::*;

/// Per-character smoothed foot placement IK state.
#[derive(Clone, Debug)]
pub struct FootIkState {
    pub(super) config: FootIkConfig,
    pub(super) active: bool,
    pub(super) has_ground: bool,
    pub(super) char_world: Mat4,
    pub(super) prev_char_pos: Option<Vec3>,
    pub(super) ground_model: [Option<GroundHit>; 2],
    pub(super) feet: [SmoothedFoot; 2],
    pub(super) hip_drop: f32,
    pub(super) weight: f32,
    pub(super) pending_dt: f32,
    pub(super) last_probe_points: Option<[Vec3; 2]>,
}

impl Default for FootIkState {
    fn default() -> Self {
        Self::new()
    }
}

impl FootIkState {
    /// Creates a new state using the shared `data/foot_ik.json` config.
    pub fn new() -> Self {
        Self::with_config(FootIkConfig::load_shared().clone())
    }

    /// Creates a new state using an explicit [`FootIkConfig`].
    pub fn with_config(config: FootIkConfig) -> Self {
        Self {
            config,
            active: true,
            has_ground: false,
            char_world: Mat4::IDENTITY,
            prev_char_pos: None,
            ground_model: [None, None],
            feet: [SmoothedFoot::default(); 2],
            hip_drop: 0.0,
            weight: 0.0,
            pending_dt: 0.0,
            last_probe_points: None,
        }
    }

    /// World XZ points to probe next, from the feet of the last solved pose.
    /// Returns `None` when disabled or never solved.
    pub fn probe_points(&self) -> Option<[Vec3; 2]> {
        if !self.config.enabled {
            return None;
        }
        self.last_probe_points
    }

    /// Stores this frame's ground under each foot, plus the character transform.
    pub fn set_ground(
        &mut self,
        left: Option<GroundHit>,
        right: Option<GroundHit>,
        char_world: Mat4,
    ) {
        if !char_world.is_finite() || char_world.determinant().abs() <= DET_EPS {
            return;
        }
        let char_pos = char_world.w_axis.truncate();
        if let Some(prev) = self.prev_char_pos
            && prev.distance_squared(char_pos) > TELEPORT_DIST_SQ
        {
            self.reset_smoothing();
        }
        self.prev_char_pos = Some(char_pos);
        self.char_world = char_world;
        let inv = char_world.inverse();
        self.ground_model = [
            left.and_then(|h| hit_to_model(h, inv)),
            right.and_then(|h| hit_to_model(h, inv)),
        ];
        self.has_ground = true;
    }

    /// Enables or disables foot IK smoothing (false in air, on ladders, in cars, swimming, dead).
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// Advances overall weight smoothing and records elapsed time for offset smoothing.
    pub fn tick(&mut self, dt: f32, speed: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let clean_speed = if speed.is_finite() { speed.max(0.0) } else { 0.0 };
        let target_w = if self.config.enabled && self.active {
            self.speed_weight(clean_speed)
        } else {
            0.0
        };
        let alpha = exp_alpha(self.config.weight_rate, dt);
        self.weight += (target_w - self.weight) * alpha;
        self.pending_dt += dt;
    }

    /// Returns the current overall foot IK weight in `[0, 1]`.
    pub fn weight(&self) -> f32 {
        self.weight
    }
}

impl FootIkState {
    pub(super) fn reset_smoothing(&mut self) {
        self.feet = [SmoothedFoot::default(); 2];
        self.hip_drop = 0.0;
        self.weight = 0.0;
        self.pending_dt = 0.0;
        self.last_probe_points = None;
    }

    pub(super) fn speed_weight(&self, speed: f32) -> f32 {
        let max_full = self.config.max_speed_full_weight;
        if speed <= max_full {
            return 1.0;
        }
        let run_speed = crate::blend::RUN_BLEND.max(max_full + MIN_RUN_SPAN);
        let t = ((speed - max_full) / (run_speed - max_full)).clamp(0.0, 1.0);
        let min_w = self.config.min_weight_at_run.clamp(0.0, 1.0);
        1.0 + (min_w - 1.0) * t
    }

    pub(super) fn update_probe_points(&mut self, joints: &FootJoints, globals: &[Mat4], n: usize) {
        let fallback = self.char_world.w_axis.truncate();
        let left = joints.left.filter(|l| l.foot < n).map_or(fallback, |l| {
            self.char_world.transform_point3(globals[l.foot].w_axis.truncate())
        });
        let right = joints.right.filter(|r| r.foot < n).map_or(fallback, |r| {
            self.char_world.transform_point3(globals[r.foot].w_axis.truncate())
        });
        self.last_probe_points = Some([left, right]);
    }
}
