//! Cached skeleton joint indices modified by the aim controller.

/// Cached skeleton joint indices modified by `AimController::apply`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AimJoints {
    pub spine: Option<usize>,
    pub chest: Option<usize>,
    pub neck: Option<usize>,
    pub head: Option<usize>,
    pub upper_arm_r: Option<usize>,
}

impl AimJoints {
    /// Resolves joint indices by canonical skeleton bone name.
    pub fn from_names(names: &[&str]) -> Self {
        let find = |target: &str| names.iter().position(|&n| n == target);
        Self {
            spine: find("spine"),
            chest: find("chest"),
            neck: find("neck"),
            head: find("head"),
            upper_arm_r: find("upper_arm_R"),
        }
    }
}
