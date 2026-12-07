//! Cached finger/thumb joint indices.

/// Cached joint indices for the 8 finger/thumb bones (resolved once at init).
#[derive(Clone, Copy, Debug, Default)]
pub struct GripJoints {
    pub thumb_1_l: Option<usize>,
    pub thumb_2_l: Option<usize>,
    pub fingers_1_l: Option<usize>,
    pub fingers_2_l: Option<usize>,
    pub thumb_1_r: Option<usize>,
    pub thumb_2_r: Option<usize>,
    pub fingers_1_r: Option<usize>,
    pub fingers_2_r: Option<usize>,
}

impl GripJoints {
    /// Resolves finger joint indices from skeleton joint names.
    pub fn from_names(names: &[&str]) -> Self {
        let find = |target: &str| names.iter().position(|&n| n == target);
        Self {
            thumb_1_l: find("thumb_1_L"),
            thumb_2_l: find("thumb_2_L"),
            fingers_1_l: find("fingers_1_L"),
            fingers_2_l: find("fingers_2_L"),
            thumb_1_r: find("thumb_1_R"),
            thumb_2_r: find("thumb_2_R"),
            fingers_1_r: find("fingers_1_R"),
            fingers_2_r: find("fingers_2_R"),
        }
    }
}
