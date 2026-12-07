use engine::EngineArgs;

use super::pose::{PoseSpec, parse_pose_flag};

/// Runtime state for animation screenshot dev flags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimShotState {
    pub pose: Option<PoseSpec>,
    pub pose_applied: bool,
    pub pose_frozen: bool,
    pub weapon: Option<String>,
    pub cam_yaw_rad: Option<f32>,
    /// `--cam-dist=<m>`: the spring length of the orbit camera (close pictures of a hold, R53-11).
    pub cam_dist: Option<f32>,
    pub block: bool,
    pub sprint: bool,
}

impl AnimShotState {
    /// Parses `--pose`, `--weapon`, `--cam-yaw`, `--block`, and `--sprint` from CLI args.
    pub fn from_args(args: &EngineArgs) -> Self {
        let pose = args.value("--pose").and_then(parse_pose_flag);
        let weapon = args
            .value("--weapon")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let cam_yaw_rad = args
            .value("--cam-yaw")
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map(f32::to_radians);
        let cam_dist = args
            .value("--cam-dist")
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.0);
        Self {
            pose,
            pose_applied: false,
            pose_frozen: false,
            weapon,
            cam_yaw_rad,
            cam_dist,
            block: args.flag("--block"),
            sprint: args.flag("--sprint"),
        }
    }

    /// True once `--pose` has been applied and the animator should stay frozen.
    pub fn is_pose_frozen(&self) -> bool {
        self.pose_frozen
    }

    /// Applies `--block` (right-mouse aim) and `--sprint` (with `--autowalk`) to player actions.
    pub fn apply_actions(&self, actions: &mut game::Actions, autowalk: bool) {
        if self.block {
            actions.aim = true;
        }
        if self.sprint {
            actions.sprint = true;
            if autowalk {
                actions.move_vec.y = -1.0;
            }
        }
    }

    /// Returns the orbited camera yaw when `--cam-yaw=<deg>` is set (`0` = behind, `90` = right, `180` = front).
    pub fn orbit_camera_yaw(&self, player_yaw: f32) -> Option<f32> {
        self.cam_yaw_rad.map(|offset| player_yaw + offset)
    }
}
