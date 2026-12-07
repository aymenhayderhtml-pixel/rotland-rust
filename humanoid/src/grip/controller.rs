//! Per-character grip state that fades toward the target pose.

use glam::{Quat, Vec3};

use super::apply::{apply_fingers, apply_thumb};
use super::{GripClass, GripJoints, GripPose, GripTable};

/// Per-character procedural grip state that fades with weapon and off-hand grip changes.
#[derive(Clone, Debug)]
pub struct GripController {
    class: GripClass,
    target: GripPose,
    current: GripPose,
    fade_rate: f32,
    max_fingers_rad: f32,
    max_thumb_rad: f32,
}

impl Default for GripController {
    fn default() -> Self {
        Self::new()
    }
}

impl GripController {
    /// Creates a controller using the shared `data/grips.json` table.
    pub fn new() -> Self {
        Self::with_table(GripTable::load_shared())
    }

    /// Creates a controller using an explicit `GripTable` (preferred for tests).
    pub fn with_table(table: &GripTable) -> Self {
        Self {
            class: GripClass::None,
            target: GripPose::default(),
            current: GripPose::default(),
            fade_rate: table.fade_rate,
            max_fingers_rad: table.max_fingers_rad,
            max_thumb_rad: table.max_thumb_rad,
        }
    }

    /// Updates the target grip class from the shared table.
    pub fn set_class(&mut self, class: GripClass) {
        self.set_class_from_table(class, GripTable::load_shared());
    }

    /// Updates the target grip class from an explicit `GripTable`.
    pub fn set_class_from_table(&mut self, class: GripClass, table: &GripTable) {
        if self.class == class {
            return;
        }
        self.class = class;
        self.target = table.for_class(class);
        self.fade_rate = table.fade_rate;
        self.max_fingers_rad = table.max_fingers_rad;
        self.max_thumb_rad = table.max_thumb_rad;
    }

    /// Advances curl weights smoothly; left hand curls only while `left_holding` is true.
    pub fn tick(&mut self, dt: f32, left_holding: bool) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let k = 1.0 - (-self.fade_rate * dt).exp();
        let left_t = if left_holding { self.target.left_thumb } else { 0.0 };
        let left_f = if left_holding { self.target.left_fingers } else { 0.0 };

        self.current.right_thumb += (self.target.right_thumb - self.current.right_thumb) * k;
        self.current.right_fingers += (self.target.right_fingers - self.current.right_fingers) * k;
        self.current.left_thumb += (left_t - self.current.left_thumb) * k;
        self.current.left_fingers += (left_f - self.current.left_fingers) * k;
    }

    /// Returns `(right_thumb, right_fingers, left_thumb, left_fingers)` current curl weights.
    pub fn curls(&self) -> (f32, f32, f32, f32) {
        (
            self.current.right_thumb,
            self.current.right_fingers,
            self.current.left_thumb,
            self.current.left_fingers,
        )
    }

    /// Applies procedural finger/thumb curls in place to `local` pose transforms.
    pub fn apply(&self, joints: &GripJoints, local: &mut [(Vec3, Quat, Vec3)]) {
        // Right hand (+Z rotates fingers from +Y toward -X palm; -X opposes thumb)
        apply_fingers(local, joints.fingers_1_r, joints.fingers_2_r, self.current.right_fingers * self.max_fingers_rad);
        apply_thumb(local, joints.thumb_1_r, joints.thumb_2_r, self.current.right_thumb * self.max_thumb_rad, 1.0);

        // Left hand (-Z rotates fingers from +Y toward +X palm; +X opposes thumb)
        apply_fingers(local, joints.fingers_1_l, joints.fingers_2_l, -self.current.left_fingers * self.max_fingers_rad);
        apply_thumb(local, joints.thumb_1_l, joints.thumb_2_l, -self.current.left_thumb * self.max_thumb_rad, -1.0);
    }
}
