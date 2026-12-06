use super::*;

/// World-space surface hit beneath a foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundHit {
    pub point: Vec3,
    pub normal: Vec3,
}

/// Joint indices for one leg chain (`thigh -> shin -> foot`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegJoints {
    pub thigh: usize,
    pub shin: usize,
    pub foot: usize,
}

impl LegJoints {
    pub(super) fn from_names(
        names: &[&str],
        thigh_names: &[&str],
        shin_names: &[&str],
        foot_names: &[&str],
    ) -> Option<Self> {
        Some(Self {
            thigh: find_any(names, thigh_names)?,
            shin: find_any(names, shin_names)?,
            foot: find_any(names, foot_names)?,
        })
    }
}

/// Skeleton joint indices used by foot IK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootJoints {
    pub hips: usize,
    pub left: Option<LegJoints>,
    pub right: Option<LegJoints>,
}

impl FootJoints {
    /// Resolves hip and leg joint indices by name, returning `None` if hips or both legs are absent.
    pub fn from_names(names: &[&str]) -> Option<Self> {
        let hips = find_any(names, &["hips", "pelvis"])?;
        let left = LegJoints::from_names(
            names,
            &["thigh_L", "upper_leg_L"],
            &["shin_L", "lower_leg_L", "calf_L"],
            &["foot_L", "ankle_L"],
        );
        let right = LegJoints::from_names(
            names,
            &["thigh_R", "upper_leg_R"],
            &["shin_R", "lower_leg_R", "calf_R"],
            &["foot_R", "ankle_R"],
        );
        if left.is_none() && right.is_none() {
            return None;
        }
        Some(Self { hips, left, right })
    }

    pub(super) fn leg(self, side: usize) -> Option<LegJoints> {
        match side {
            0 => self.left,
            1 => self.right,
            _ => None,
        }
    }
}
