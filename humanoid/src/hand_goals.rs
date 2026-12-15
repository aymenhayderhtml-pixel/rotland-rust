//! Hand goals for seated riding (V3.1 F1-HANDS): where each hand should be, in the character's own
//! frame (model space, metres: x right, y up, -z forward), and the two-bone IK that puts both hands
//! there. The numbers live in `data/hand_grips.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

use crate::ik::{bone_rotation_from_dir, forward_kinematics, solve_two_bone_ik};

/// The elbow bend for the right arm (down and outward to the right), mirror of `LEFT_ELBOW_POLE`.
const RIGHT_ELBOW_POLE: Vec3 = Vec3::new(0.6, -0.8, 0.0);

/// Where the two hands should be, in model space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandGoals {
    pub left: Vec3,
    pub right: Vec3,
}

/// Joint indices of one arm: shoulder, upper arm, forearm, hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArmJoints {
    pub shoulder: usize,
    pub upper: usize,
    pub fore: usize,
    pub hand: usize,
}

/// The joints of both arms `[left, right]`, or `None` when the skeleton lacks one of them.
pub fn arm_joints(names: &[&str]) -> Option<[ArmJoints; 2]> {
    let find = |n: &str| names.iter().position(|j| *j == n);
    let arm = |s: &str| {
        Some(ArmJoints {
            shoulder: find(&format!("shoulder_{s}"))?,
            upper: find(&format!("upper_arm_{s}"))?,
            fore: find(&format!("forearm_{s}"))?,
            hand: find(&format!("hand_{s}"))?,
        })
    };
    Some([arm("L")?, arm("R")?])
}

/// One grip point pair, in model space.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct GripPoints {
    pub left: [f32; 3],
    pub right: [f32; 3],
}

impl GripPoints {
    /// The pair as hand goals.
    pub fn goals(&self) -> HandGoals {
        HandGoals { left: Vec3::from(self.left), right: Vec3::from(self.right) }
    }
}

/// The grip numbers of each riding vehicle (`data/hand_grips.json`).
#[derive(Clone, Debug, Deserialize)]
pub struct HandGripConfig {
    pub bike: GripPoints,
    pub horse: GripPoints,
    /// Right-hand stock point per gun class (`pistol`, `rifle`, `shotgun`), model space (F2-GUN).
    #[serde(default)]
    pub guns: HashMap<String, [f32; 3]>,
}

impl Default for HandGripConfig {
    fn default() -> Self {
        Self {
            bike: GripPoints { left: [-0.22, 0.95, -0.55], right: [0.22, 0.95, -0.55] },
            horse: GripPoints { left: [-0.20, 0.95, -0.60], right: [0.20, 0.95, -0.60] },
            guns: HashMap::from([
                ("pistol".to_string(), [0.10, 1.25, -0.20]),
                ("rifle".to_string(), [0.08, 1.30, -0.10]),
                ("shotgun".to_string(), [0.08, 1.30, -0.10]),
            ]),
        }
    }
}

impl HandGripConfig {
    /// The right-hand stock point of a gun class (`pistol`, `rifle`, `shotgun`), if any.
    pub fn gun_stock(&self, class: &str) -> Option<Vec3> {
        self.guns.get(class).map(|p| Vec3::from(*p))
    }

    /// Parses the grip numbers from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads and caches `data/hand_grips.json`, falling back to the defaults.
    pub fn load_shared() -> &'static HandGripConfig {
        static CONFIG: OnceLock<HandGripConfig> = OnceLock::new();
        CONFIG.get_or_init(|| {
            let path = paths::repo_path("data/hand_grips.json");
            match std::fs::read_to_string(&path) {
                Ok(text) => Self::from_json(&text).unwrap_or_else(|err| {
                    log::warn!("failed to parse {}: {err}; using defaults", path.display());
                    Self::default()
                }),
                Err(err) => {
                    log::warn!("failed to read {}: {err}; using defaults", path.display());
                    Self::default()
                }
            }
        })
    }
}

/// Runs forward kinematics for the local pose into `globals` (model space).
pub fn fill_globals(parents: &[Option<usize>], order: &[usize], local: &[(Vec3, Quat, Vec3)], globals: &mut Vec<Mat4>) {
    globals.resize(parents.len(), Mat4::IDENTITY);
    forward_kinematics(parents, order, local, globals);
}

/// A gun in both hands (F2-GUN): where the right hand holds it and how the weapon sits in that hand.
#[derive(Clone, Copy, Debug)]
pub struct GunPose {
    /// Right hand goal, model space (the grip near the shoulder).
    pub stock: Vec3,
    /// Weapon hold offset and tilt in the right hand (`HoldTransform`).
    pub hold_pos: Vec3,
    pub hold_rot_deg: Vec3,
    /// Left hand grip point in the weapon's own frame.
    pub off: Vec3,
}

/// Solves both arms for a gun: the right hand goes to the stock point, then the left hand goes to the
/// off-hand grip on the weapon in that hand. Shoulders do not move.
pub fn apply_gun_hands(
    parents: &[Option<usize>],
    order: &[usize],
    local: &mut [(Vec3, Quat, Vec3)],
    arms: &[ArmJoints; 2],
    gun: &GunPose,
    globals: &mut Vec<Mat4>,
) {
    fill_globals(parents, order, local, globals);
    solve_arm(local, globals, &arms[1], gun.stock, RIGHT_ELBOW_POLE);
    fill_globals(parents, order, local, globals);
    let socket = globals[arms[1].hand] * crate::weapon::weapon_hand_offset(gun.hold_pos, gun.hold_rot_deg);
    let left = socket.transform_point3(gun.off);
    solve_arm(local, globals, &arms[0], left, crate::ik::LEFT_ELBOW_POLE);
}

/// Solves both arms so the hands reach `goals`. Shoulders do not move, so one forward pass serves both.
pub fn apply_hand_goals(
    parents: &[Option<usize>],
    order: &[usize],
    local: &mut [(Vec3, Quat, Vec3)],
    arms: &[ArmJoints; 2],
    goals: HandGoals,
    globals: &mut Vec<Mat4>,
) {
    fill_globals(parents, order, local, globals);
    solve_arm(local, globals, &arms[0], goals.left, crate::ik::LEFT_ELBOW_POLE);
    solve_arm(local, globals, &arms[1], goals.right, RIGHT_ELBOW_POLE);
}

/// Two-bone IK for one arm: the hand moves to `goal`, the elbow bends along `pole`.
fn solve_arm(local: &mut [(Vec3, Quat, Vec3)], globals: &[Mat4], arm: &ArmJoints, goal: Vec3, pole: Vec3) {
    let m_sh = globals[arm.shoulder];
    let shoulder = m_sh.transform_point3(local[arm.upper].0);
    let l1 = local[arm.fore].0.length();
    let l2 = local[arm.hand].0.length();
    if l1 < 1e-3 || l2 < 1e-3 {
        return;
    }
    let elbow = solve_two_bone_ik(shoulder, goal, l1, l2, pole);
    let to_goal = (goal - shoulder).normalize_or_zero();
    let mut normal = to_goal.cross(pole);
    if normal.length_squared() < 1e-5 {
        normal = to_goal.cross(Vec3::Y);
    }
    let normal = normal.normalize_or_zero();
    let r_ua = bone_rotation_from_dir(elbow - shoulder, normal);
    let (_, r_sh, _) = m_sh.to_scale_rotation_translation();
    local[arm.upper].1 = (r_sh.inverse() * r_ua).normalize();
    let r_fa = bone_rotation_from_dir(goal - elbow, normal);
    local[arm.fore].1 = (r_ua.inverse() * r_fa).normalize();
}

/// The hand joints' model-space positions `[left, right]` after the pose has been solved.
pub fn hand_points(arms: &[ArmJoints; 2], globals: &[Mat4]) -> [Vec3; 2] {
    [
        globals[arms[0].hand].transform_point3(Vec3::ZERO),
        globals[arms[1].hand].transform_point3(Vec3::ZERO),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_grips_are_mirrored_and_in_front() {
        let cfg = HandGripConfig::default();
        assert!(cfg.bike.left[0] < 0.0 && cfg.bike.right[0] > 0.0);
        assert!(cfg.bike.left[2] < 0.0, "grips are in front (-z)");
        assert_eq!(cfg.bike.left[1], cfg.bike.right[1]);
    }

    #[test]
    fn json_parses_both_vehicles() {
        let text = r#"{"bike":{"left":[-0.1,1.0,-0.5],"right":[0.1,1.0,-0.5]},
            "horse":{"left":[-0.2,0.9,-0.6],"right":[0.2,0.9,-0.6]}}"#;
        let cfg = HandGripConfig::from_json(text).expect("valid json");
        assert_eq!(cfg.horse.goals().right, Vec3::new(0.2, 0.9, -0.6));
    }

    #[test]
    fn gun_stock_only_for_gun_classes() {
        let cfg = HandGripConfig::default();
        assert!(cfg.gun_stock("rifle").is_some());
        assert!(cfg.gun_stock("pistol").is_some());
        assert!(cfg.gun_stock("bow").is_none());
    }

    #[test]
    fn arm_joints_need_both_arms() {
        let names = ["hips", "shoulder_L", "upper_arm_L", "forearm_L", "hand_L"];
        assert!(arm_joints(&names).is_none());
    }
}
