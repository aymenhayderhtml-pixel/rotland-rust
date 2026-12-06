use super::*;

/// Skeleton joint indices used by procedural body lean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionJoints {
    pub hips: Option<usize>,
    pub spine: Option<usize>,
    pub chest: Option<usize>,
}

impl MotionJoints {
    /// Resolves `hips`, `spine` and `chest` indices from skeleton joint names.
    pub fn from_names(names: &[&str]) -> Self {
        let find = |target: &str| names.iter().position(|&n| n == target);
        Self {
            hips: find("hips"),
            spine: find("spine"),
            chest: find("chest"),
        }
    }
}

/// Borrowed references to the 8 directional movement and turn-in-place clips.
#[derive(Clone, Copy, Default)]
pub struct MotionClips<'a> {
    pub walk_back: Option<&'a Clip>,
    pub run_back: Option<&'a Clip>,
    pub strafe_l: Option<&'a Clip>,
    pub strafe_r: Option<&'a Clip>,
    pub run_strafe_l: Option<&'a Clip>,
    pub run_strafe_r: Option<&'a Clip>,
    pub turn_l: Option<&'a Clip>,
    pub turn_r: Option<&'a Clip>,
}

impl<'a> MotionClips<'a> {
    /// Looks up the 8 directional and turn clips from an animator's clip map.
    pub fn from_map(clips: &'a HashMap<String, Clip>) -> Self {
        Self {
            walk_back: clips.get("move_walk_back"),
            run_back: clips.get("move_run_back"),
            strafe_l: clips.get("move_strafe_l"),
            strafe_r: clips.get("move_strafe_r"),
            run_strafe_l: clips.get("move_run_strafe_l"),
            run_strafe_r: clips.get("move_run_strafe_r"),
            turn_l: clips.get("move_turn_l"),
            turn_r: clips.get("move_turn_r"),
        }
    }

    pub(super) fn as_slots(&self) -> ClipSlots<&'a Clip> {
        ClipSlots {
            walk_back: self.walk_back,
            run_back: self.run_back,
            strafe_l: self.strafe_l,
            strafe_r: self.strafe_r,
            run_strafe_l: self.run_strafe_l,
            run_strafe_r: self.run_strafe_r,
            turn_l: self.turn_l,
            turn_r: self.turn_r,
        }
    }
}

/// Generic clip handles matching `MotionClips`, used for non-allocating sampling and unit tests.
#[derive(Clone, Copy, Default)]
pub(crate) struct ClipSlots<T> {
    pub walk_back: Option<T>,
    pub run_back: Option<T>,
    pub strafe_l: Option<T>,
    pub strafe_r: Option<T>,
    pub run_strafe_l: Option<T>,
    pub run_strafe_r: Option<T>,
    pub turn_l: Option<T>,
    pub turn_r: Option<T>,
}

/// Sampling parameters for lower-body directional and turn clip blending.
#[derive(Clone, Copy)]
pub(crate) struct LegSampleParams<'a> {
    pub time_loco: f32,
    pub run_fraction: f32,
    pub lower_mask: &'a [f32],
}
