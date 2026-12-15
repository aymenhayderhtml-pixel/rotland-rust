//! Humanoid skeletal animator and layered pose pipeline.
//!
//! Evaluates base locomotion -> air -> crouch -> stance -> aim -> action/swing ->
//! additive -> left-hand IK -> full-body override -> skin matrices without per-frame allocations.

use std::collections::HashMap;
use glam::{Mat4, Vec3};
use pack::{Clip, Skeleton};
use crate::action::ActionState;
use crate::action_anim::ActionAnimState;
use crate::aim::{AimController, AimJoints};
use crate::airborne::AirState;
use crate::anim_config::AnimConfig;
use crate::clip_events::{ClipEventTable, EventQueue};
use crate::foot_ik::{FootIkState, FootJoints};
use crate::full_body::FullBodyState;
use crate::grip::{GripController, GripJoints};
use crate::incline::InclineState;
use crate::layers::LayerStack;
use crate::mask::BoneMasks;
use crate::motion::{MotionJoints, MotionState};
use crate::pose_buffer::PosePool;
use crate::posture::PostureState;
use crate::car_anim::CarAnimState;
use crate::ladder_anim::LadderAnimState;
use crate::stance::StanceController;
use crate::swim::SwimState;
use crate::wound_anim::WoundAnimState;

mod inputs;
mod actions;
mod update;
mod advance;
mod apply;

const POSE_POOL_BUFFERS: usize = 3; // new: DECISIONS 2026-11-23
const LAYER_EPSILON: f32 = 0.001; // godot: HumanoidAnimTree.cs:210
const SWING_MAX_TIME: f32 = 0.70; // godot: poses_combat.py:47
const DEFAULT_OFF_HAND_GRIP: Vec3 = Vec3::new(0.0, 0.0, 0.10); // godot: HumanoidVisual.cs:95

/// Per-character humanoid animation state machine.
pub struct HumanoidAnimator {
    config: AnimConfig,
    clips: HashMap<String, Clip>,
    masks: BoneMasks,
    layers: LayerStack,
    pool: PosePool,
    parents: Vec<Option<usize>>,
    order: Vec<usize>,
    weapon_name: Option<String>,
    two_handed: bool,
    off_hand_grip: Option<Vec3>,
    stance: StanceController,
    aim: AimController,
    aim_joints: AimJoints,
    motion: MotionState,
    motion_joints: MotionJoints,
    air: AirState,
    air_driven: bool,
    posture: PostureState,
    wound: WoundAnimState,
    swim: SwimState,
    ladder: LadderAnimState,
    car: CarAnimState,
    incline: InclineState,
    foot_ik: FootIkState,
    foot_joints: Option<FootJoints>,
    foot_globals: Vec<Mat4>,
    grip: GripController,
    grip_joints: GripJoints,
    hand_arms: Option<[crate::hand_goals::ArmJoints; 2]>,
    hand_goals: Option<crate::hand_goals::HandGoals>,
    /// Right-hand stock point of the held gun (F2-GUN); `None` for other weapons.
    gun_stock: Option<Vec3>,
    hand_globals: Vec<Mat4>,
    hands_actual: Option<[Vec3; 2]>,
    hands_goal: [Option<Vec3>; 2],
    /// Chest joint index, and both hands relative to it (metres, `pose` report `Lrel`/`Rrel`).
    hand_chest: Option<usize>,
    hands_rel: Option<[Vec3; 2]>,
    blend_pos: f32,
    tempo_scale: f32,
    time_idle: f32,
    action: Option<ActionState>,
    action_anim: ActionAnimState,
    /// Set by `set_aim_pose` for this frame: the Aim layer belongs to the saddle pose (R53-11).
    aim_pose_held: bool,
    /// Whether that frame's saddle pose is an upper-body clip (true) or none (false).
    aim_pose_on: bool,
    full_body: Option<FullBodyState>,
    events: ClipEventTable,
    event_queue: EventQueue,
    dying: bool,
    death_clip: Option<String>,
    held_pose: Option<String>,
    pose_time: f32,
    update_interval: f32,
    accumulated_dt: f32,
    dirty: bool,
    cached_skin: Vec<Mat4>,
}

impl HumanoidAnimator {
    /// Creates an animator loading shared tuning from `data/animation.json`.
    pub fn new(skeleton: &Skeleton, clips: &[Clip]) -> Self {
        Self::with_config(skeleton, clips, AnimConfig::load_shared().clone())
    }

    /// Creates an animator using an explicit `AnimConfig` (preferred for tests).
    pub fn with_config(skeleton: &Skeleton, clips: &[Clip], config: AnimConfig) -> Self {
        let n = skeleton.joints.len();
        let joint_names: Vec<&str> = skeleton.joints.iter().map(|j| j.name.as_str()).collect();
        let masks = BoneMasks::new(&joint_names);
        let aim_joints = AimJoints::from_names(&joint_names);
        let motion_joints = MotionJoints::from_names(&joint_names);
        let foot_joints = FootJoints::from_names(&joint_names);
        let grip_joints = GripJoints::from_names(&joint_names);
        let hand_arms = crate::hand_goals::arm_joints(&joint_names);
        let hand_chest = joint_names.iter().position(|j| *j == "chest");
        let parents: Vec<Option<usize>> = skeleton
            .joints
            .iter()
            .map(|j| j.parent.map(|p| p as usize))
            .collect();
        let order = crate::ik::parent_first_order(&parents);
        let mut map = HashMap::with_capacity(clips.len());
        for c in clips {
            map.insert(c.name.clone(), c.clone());
        }
        let events = ClipEventTable::from_config_filtered(&config, |name| map.contains_key(name));
        let layers = LayerStack::new(&config);
        Self {
            config,
            clips: map,
            masks,
            layers,
            pool: PosePool::new(n, POSE_POOL_BUFFERS),
            parents,
            order,
            weapon_name: None,
            two_handed: false,
            off_hand_grip: None,
            stance: StanceController::new(),
            aim: AimController::new(),
            aim_joints,
            motion: MotionState::new(),
            motion_joints,
            air: AirState::new(),
            air_driven: false,
            posture: PostureState::new(),
            wound: WoundAnimState::new(),
            swim: SwimState::new(),
            ladder: LadderAnimState::new(),
            car: CarAnimState::new(),
            incline: InclineState::new(),
            foot_ik: FootIkState::new(),
            foot_joints,
            foot_globals: vec![Mat4::IDENTITY; n],
            grip: GripController::new(),
            grip_joints,
            hand_arms,
            hand_goals: None,
            gun_stock: None,
            hand_globals: vec![Mat4::IDENTITY; n],
            hands_actual: None,
            hands_goal: [None, None],
            hand_chest,
            hands_rel: None,
            blend_pos: 0.0,
            tempo_scale: 1.0, // new: DECISIONS 2026-11-23
            time_idle: 0.0,
            action: None,
            action_anim: ActionAnimState::new(),
            aim_pose_held: false,
            aim_pose_on: false,
            full_body: None,
            events,
            event_queue: EventQueue::default(),
            dying: false,
            death_clip: None,
            held_pose: None,
            pose_time: 0.0,
            update_interval: 0.0,
            accumulated_dt: 0.0,
            dirty: true,
            cached_skin: vec![Mat4::IDENTITY; n],
        }
    }
}
