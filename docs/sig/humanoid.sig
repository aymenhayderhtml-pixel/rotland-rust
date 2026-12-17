humanoid/src/action.rs
pub struct ActionState { clip_name: String, time: f32, duration: f32, speed: f32, fade_in: f32, fade_out: f32 } // An active one-shot action (e.g. melee attack, gun fire, reload, flinch).
ActionState::new(clip_name: String, clip_duration: f32, speed: f32) -> Self
ActionState::with_fades(clip_name: String, clip_duration: f32, speed: f32, fade_in: f32, fade_out: f32,) -> Self // Creates a one-shot action with explicit fade-in and fade-out durations.
ActionState::weight(&self) -> f32 // Blend weight in 0..=1 accounting for fade in and fade out.
ActionState::is_finished(&self) -> bool

humanoid/src/action_anim.rs
pub enum ActionCue { PickUp, OpenCrate, Eat, Drink, Bandage, Build, FishCast, FishReel, FishStop } // Player interaction or item-use animation cue.
pub struct CueSpec { clip: String, full_body: bool, seconds: f32, speed: f32, fade_in: f32, fade_out: f32 } // Per-cue clip and timing settings from `data/action_anim.json`.
pub struct ActionCues { pick_up: CueSpec, open_crate: CueSpec, eat: CueSpec, drink: CueSpec, bandage: CueSpec, build: CueSpec, fish_cast: CueSpec, fish_reel: CueSpec } // All 8 playable cues from `data/action_anim.json`.
pub struct ActionAnimConfig { version: u32, cancel_speed: f32, cues: ActionCues } // Shared tuning loaded from `data/action_anim.json`.
ActionAnimConfig::from_json(json: &str) -> Result<Self, serde_json::Error> // Parses `data/action_anim.json`.
ActionAnimConfig::load_shared() -> &'static Self // Loads and caches `data/action_anim.json`, falling back to defaults if unavailable.
ActionAnimConfig::spec(&self, cue: ActionCue) -> Option<&CueSpec> // Returns the cue specification for a playable cue (`FishStop` returns `None`).
pub enum ActionAnimCommand { None, StartFullBody, StopFullBody } // Command returned to `HumanoidAnimator` when full-body state needs updating.
pub struct ActionAnimState { config: &'static ActionAnimConfig, driven: bool, move_speed: f32, active: Option<ActiveCue>, upper_needs_release: bool } // Tracks the currently playing action cue without per-frame allocations.
ActionAnimState::new() -> Self // Creates an idle action-cue state using the shared `data/action_anim.json`.
ActionAnimState::with_config(config: &'static ActionAnimConfig) -> Self // Creates an idle action-cue state with an explicit config (for tests).
ActionAnimState::is_driven(&self) -> bool
ActionAnimState::active_cue(&self) -> Option<ActionCue>
ActionAnimState::is_upper_active(&self) -> bool
ActionAnimState::is_full_body_active(&self) -> bool
ActionAnimState::weight(&self) -> f32
ActionAnimState::set_move_speed(&mut self, speed: f32) // Records the latest horizontal movement speed in m/s.
ActionAnimState::play_cue(&mut self, cue: ActionCue, blocked: bool) -> ActionAnimCommand // Starts or stops a cue. Returns any full-body command for the animator.
ActionAnimState::clip_name(&self, cue: ActionCue) -> Option<&'static str> // Returns the clip name for a playable cue.
ActionAnimState::tick(&mut self, dt: f32, blocked: bool) -> ActionAnimCommand // Advances active cue timing and checks movement/blocked cancellation.
ActionAnimState::apply_upper(&mut self, layers: &mut LayerStack) // Writes the active upper-body cue into `LayerId::Action` (or releases it when done).

humanoid/src/aim.rs

humanoid/src/aim/config.rs
pub struct PitchBones { spine: f32, chest: f32, neck: f32, head: f32 } // Per-bone pitch distribution weights from `data/aim.json`.
pub struct AimClassConfig { kick_deg: f32, kick_back: f32, stiffness: f32, damping: f32, reload_clip: Option<String> } // Per-weapon-class recoil spring tuning and optional reload clip name.
pub struct AimConfig { version: u32, max_pitch_up_deg: f32, max_pitch_down_deg: f32, pitch_bones: PitchBones, carry_pitch_fraction: f32, pitch_rate: f32, classes: HashMap<String, AimClassConfig>, max_kick_deg: f32 } // Parsed configuration from `data/aim.json`.
AimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses an `aim.json` document.
AimConfig::load_shared() -> &'static AimConfig // Cached with `OnceLock` from `paths::repo_path("data/aim.json")`.
AimConfig::class_for(&self, class: StanceClass) -> Option<&AimClassConfig> // Looks up recoil and reload settings for a `StanceClass`.

humanoid/src/aim/controller.rs
pub struct AimController { config: AimConfig, class: Option<StanceClass>, target_pitch: f32, smoothed_pitch: f32, recoil_deg: f32, recoil_vel: f32, reload_remaining: f32 } // Per-character upper-body look pitch, recoil spring, and reload timer.
AimController::new() -> Self // Creates a controller backed by the shared `data/aim.json` config.
AimController::with_config(config: AimConfig) -> Self // Creates a controller with an explicit `AimConfig` (preferred for unit tests).
AimController::set_class(&mut self, class: Option<StanceClass>) // Updates the equipped weapon class; stops any active recoil and reload.
AimController::set_look_pitch(&mut self, radians: f32) // Sets camera look pitch in radians (positive looks upward), clamped to configured limits.
AimController::fire(&mut self) // Adds one shot's recoil kick for the active weapon class, capped at `maxKickDeg`.
AimController::start_reload(&mut self, seconds: f32, clip_duration: impl Fn(&str) -> Option<f32>,) -> Option<(&str, f32)> // Returns the reload clip name and playback speed that makes the clip last `seconds`.
AimController::cancel_reload(&mut self) // Stops any active reload timer immediately.
AimController::is_reloading(&self) -> bool // Returns `true` while a reload started via `start_reload` is still running.
AimController::tick(&mut self, dt: f32) // Advances look-pitch smoothing, closed-form recoil spring, and reload timer by `dt` seconds.
AimController::apply(&self, joints: &AimJoints, local: &mut [LocalTransform], aim_weight: f32) // Applies look pitch and weapon recoil to the local pose. `aim_weight` is in `0..=1`.
AimController::kick_deg(&self) -> f32 // Current recoil kick angle in degrees.
AimController::smoothed_pitch(&self) -> f32 // Current smoothed camera pitch in radians.

humanoid/src/aim/joints.rs
pub struct AimJoints { spine: Option<usize>, chest: Option<usize>, neck: Option<usize>, head: Option<usize>, upper_arm_r: Option<usize> } // Cached skeleton joint indices modified by `AimController::apply`.
AimJoints::from_names(names: &[&str]) -> Self // Resolves joint indices by canonical skeleton bone name.

humanoid/src/aim/spring.rs

humanoid/src/airborne.rs
pub struct AirConfig { version: u32, min_air_seconds: f32, rise_speed: f32, fall_speed: f32, air_blend_rate: f32, soft_land_speed: f32, hard_land_speed: f32, roll_min_horizontal_speed: f32, land_cooldown: f32 } // Tuning values for the airborne state machine from `data/airborne.json`.
AirConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses an `AirConfig` from JSON text.
AirConfig::load_shared() -> &'static AirConfig // Loads and caches the shared `data/airborne.json` config, falling back to defaults.
pub enum AirPhase { Grounded, Takeoff, Rise, Fall } // Phase of the jump arc the character is in.
pub enum LandingKind { Soft, Hard, Roll } // Landing animation chosen when the character touches the ground.
pub struct AirState { config: AirConfig, driven: bool, phase: AirPhase, air_time: f32, peak_fall_speed: f32, velocity: Vec3, cooldown: f32 } // Airborne phase, timers and the fastest fall speed seen since leaving the ground.
AirState::new() -> Self // Creates an inactive state using the shared `data/airborne.json` config.
AirState::with_config(config: AirConfig) -> Self // Creates an inactive state with an explicit config.
AirState::set_velocity(&mut self, velocity: Vec3) // Feeds this frame's world velocity (metres per second). Until this is called the
AirState::tick(&mut self, dt: f32, on_floor: bool) -> Option<LandingKind> // Advances one step. Returns a landing exactly once when one should play.
AirState::phase(&self) -> AirPhase // Current phase of the jump arc.
AirState::air_clip(&self) -> Option<&'static str> // Clip to play on the Air layer, or `None` while grounded.
AirState::air_target(&self) -> f32 // Air layer weight target: 0 until the character has been airborne for
AirState::landing_fades(&self) -> (f32, f32) // Short fade times for a landing clip, derived from `airBlendRate`.
pub fn landing_clip(kind: LandingKind) -> &'static str // Clip name for a landing kind.

humanoid/src/anim_config.rs
pub const CONFIG_VERSION: u32 // Schema version of `data/animation.json`.
pub const DEFAULT_DIE_FADE_IN: f32 // Default fade-in duration when entering death pose (seconds).
pub const DEFAULT_FULL_BODY_FADE_IN: f32 // Default fade-in duration for full-body clips (seconds).
pub const DEFAULT_FULL_BODY_FADE_OUT: f32 // Default fade-out duration for full-body clips (seconds).
pub struct ClipEventDef { name: String, time: f32 } // A single timed event marker on a clip in `data/animation.json`.
pub struct AnimConfig { version: u32, blend_rate: f32, action_fade_in: f32, action_fade_out: f32, die_fade_in: f32, full_body_fade_in: f32, full_body_fade_out: f32, events: HashMap<String, Vec<ClipEventDef>> } // Global animation tuning loaded from `data/animation.json` with safe built-in defaults.
AnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses an `AnimConfig` from JSON text. Omitted keys fall back to defaults.
AnimConfig::load_shared() -> &'static AnimConfig // Loads `data/animation.json` once per process, falling back to built-in defaults on error.

humanoid/src/animator.rs
pub struct HumanoidAnimator { config: AnimConfig, clips: HashMap<String, Clip>, masks: BoneMasks, layers: LayerStack, pool: PosePool, parents: Vec<Option<usize>>, order: Vec<usize>, weapon_name: Option<String>, two_handed: bool, off_hand_grip: Option<Vec3>, stance: StanceController, aim: AimController, aim_joints: AimJoints, motion: MotionState, motion_joints: MotionJoints, air: AirState, air_driven: bool, posture: PostureState, wound: WoundAnimState, swim: SwimState, ladder: LadderAnimState, car: CarAnimState, incline: InclineState, foot_ik: FootIkState, foot_joints: Option<FootJoints>, foot_globals: Vec<Mat4>, grip: GripController, grip_joints: GripJoints, hand_arms: Option<[crate::hand_goals::ArmJoints; 2]>, hand_goals: Option<crate::hand_goals::HandGoals>, gun_stock: Option<Vec3>, hand_globals: Vec<Mat4>, hands_actual: Option<[Vec3; 2]>, hands_goal: [Option<Vec3>; 2], hand_chest: Option<usize>, hands_rel: Option<[Vec3; 2]>, blend_pos: f32, tempo_scale: f32, time_idle: f32, action: Option<ActionState>, action_anim: ActionAnimState, aim_pose_held: bool, aim_pose_on: bool, full_body: Option<FullBodyState>, events: ClipEventTable, event_queue: EventQueue, dying: bool, death_clip: Option<String>, held_pose: Option<String>, pose_time: f32, update_interval: f32, accumulated_dt: f32, dirty: bool, cached_skin: Vec<Mat4> } // Per-character humanoid animation state machine.
HumanoidAnimator::new(skeleton: &Skeleton, clips: &[Clip]) -> Self // Creates an animator loading shared tuning from `data/animation.json`.
HumanoidAnimator::with_config(skeleton: &Skeleton, clips: &[Clip], config: AnimConfig) -> Self // Creates an animator using an explicit `AnimConfig` (preferred for tests).

humanoid/src/animator/actions.rs
HumanoidAnimator::play_action(&mut self, clip_name: &str, speed: f32) // Starts a one-shot action on the upper body.
HumanoidAnimator::play_cue(&mut self, cue: ActionCue) // Starts the body animation for something the player just did.
HumanoidAnimator::set_aim_pose(&mut self, clip_name: Option<&str>) // Sets the upper-body clip on the Aim layer for this frame (the rider's saddle aim or swing, R53-11).
HumanoidAnimator::play_full_body(&mut self, clip: &str, opts: FullBodyOptions) -> bool // Plays a full-body clip above all other layers; returns `false` if the clip does not exist.
HumanoidAnimator::stop_full_body(&mut self, fade_out: Option<f32>) // Smoothly stops the active full-body clip using `fade_out` (or the clip's configured default).
HumanoidAnimator::is_full_body_active(&self) -> bool
HumanoidAnimator::full_body_progress(&self) -> f32
HumanoidAnimator::drain_events(&mut self, out: &mut Vec<ClipEvent>) // Moves all queued animation events into `out`.
HumanoidAnimator::play_die(&mut self)
HumanoidAnimator::play_die_clip(&mut self, clip: &str, speed: f32) // Plays `clip` once and holds the final frame until `reset_alive`; falls back to `"die"`.
HumanoidAnimator::reset_alive(&mut self)
HumanoidAnimator::hold_pose(&mut self, clip_name: &str)
HumanoidAnimator::release_pose(&mut self)
HumanoidAnimator::is_action_active(&self) -> bool
HumanoidAnimator::is_aiming(&self) -> bool // True while the character is aiming the equipped weapon (set by `set_aiming`).
HumanoidAnimator::current_action(&self) -> Option<&str>
HumanoidAnimator::action_state(&self) -> Option<&ActionState>
HumanoidAnimator::is_dying(&self) -> bool
HumanoidAnimator::layers(&self) -> &LayerStack
HumanoidAnimator::layers_mut(&mut self) -> &mut LayerStack
HumanoidAnimator::foot_ik_mut(&mut self) -> &mut FootIkState

humanoid/src/animator/advance.rs

humanoid/src/animator/apply.rs
HumanoidAnimator::write_skin(&mut self, rig: &Rig, out: &mut [Mat4]) // Writes character skin matrices into `out`.

humanoid/src/animator/inputs.rs
HumanoidAnimator::set_hand_goals(&mut self, goals: Option<HandGoals>) // Sets where both hands go while riding (model space), or `None` for the normal arm poses (F1-HANDS).
HumanoidAnimator::hand_report(&self) -> [Option<(Vec3, Vec3)> // Each hand's `(actual, goal)` in model space for `pose`; `None` for a hand with no goal.
HumanoidAnimator::hand_rel_chest(&self) -> Option<[Vec3 // Each hand's position relative to the chest joint (metres, model space), for `pose`; `None` without arms.
HumanoidAnimator::set_weapon(&mut self, weapon: Option<&str>) // Sets the equipped weapon model name (e.g. "bat", "knife", "pistol").
HumanoidAnimator::set_aiming(&mut self, aiming: bool) // Sets whether the character is aiming the currently equipped weapon.
HumanoidAnimator::set_look_pitch(&mut self, radians: f32) // Sets camera look pitch in radians (positive looks up).
HumanoidAnimator::on_gun_fired(&mut self) // Triggers weapon recoil kick for a fired shot.
HumanoidAnimator::on_reload_started(&mut self, seconds: f32) // Starts the active weapon class's reload clip scaled to last `seconds`.
HumanoidAnimator::weapon_hold(&self) -> Option<HoldTransform> // Returns the blended weapon hold transform when a stance is active, or `None` for legacy hold.
HumanoidAnimator::is_two_handed(&self) -> bool
HumanoidAnimator::off_hand_grip(&self) -> Option<Vec3>
HumanoidAnimator::set_move_velocity(&mut self, velocity: Vec3, yaw: f32) // The body's velocity and facing this frame, for side and backward steps and leaning.
HumanoidAnimator::set_posture(&mut self, speed: f32, crouching: bool, sprinting: bool, stamina_frac: f32) // Feeds crouch, sprint and stamina so the posture layers can react (third person only).
HumanoidAnimator::set_health(&mut self, frac: f32) // Feeds the player's health fraction (`0.0..=1.0`) for wounded body language.
HumanoidAnimator::wound_state(&self) -> &WoundAnimState // Returns the current wound animation state (for inspection and tests).
HumanoidAnimator::set_water(&mut self, depth: f32, swimming: bool, speed: f32, stamina_frac: f32) // Feeds lake depth, deep-water flag, horizontal speed and stamina.
HumanoidAnimator::set_ladder(&mut self, active: bool, on_rungs: bool, y: f32) // Feeds ladder climb activity, on-rungs flag and player height.
HumanoidAnimator::set_incline(&mut self, position: Vec3, on_floor: bool) // Feeds world position and grounded flag for stairs and steep-slope leg blends.
HumanoidAnimator::set_car_sit_clip(&mut self, clip: &'static str) // Chooses the seated clip used while `set_car` is seated (R49-06b: `boat_row` in a boat).
HumanoidAnimator::set_car(&mut self, seated: bool, steer: f32, flipped: bool) // Feeds car driving state: seated flag, steer angle (rad) and flipped flag.
HumanoidAnimator::set_update_interval(&mut self, interval: f32)
HumanoidAnimator::update_interval(&self) -> f32

humanoid/src/animator/update.rs
HumanoidAnimator::update(&mut self, dt: f32, locomotion: Locomotion) // Advance blends, one-shots, full-body overrides, events and animation clocks by `dt` seconds.

humanoid/src/blend.rs
pub const WALK_BLEND: f32 // Blend-line position of walk clip (PlayerController walk speed in m/s).
pub const WALK_CLIP_SPEED: f32 // Natural forward speed of walk clip in m/s.
pub const RUN_BLEND: f32 // Blend-line position of run clip (PlayerController sprint speed in m/s).
pub const RUN_CLIP_SPEED: f32 // Natural forward speed of run clip in m/s.
pub const BLEND_RATE: f32 // How quickly the blend values follow their targets (per second).
pub const ACTION_FADE_IN: f32 // Blend-in duration of a one-shot action in seconds.
pub const ACTION_FADE_OUT: f32 // Blend-out duration of a one-shot action in seconds.
pub const UPPER_BONES: &[&str] // Bones that upper-body layers (actions and aim) override.
pub struct Locomotion { speed: f32, on_floor: bool, crouching: bool } // Per-frame movement state driving locomotion and posture.
pub struct LocomotionWeights { idle: f32, walk: f32, run: f32 } // Normalized weights of idle, walk, and run on the blend line.
pub struct LocomotionClips<'a> { idle: Option<&'a pack::Clip>, walk: Option<&'a pack::Clip>, run: Option<&'a pack::Clip> } // Base locomotion clips `(idle, walk, run)` for non-allocating sampling.
pub fn locomotion_weights(blend_pos: f32) -> LocomotionWeights // Computes idle-walk-run blend weights given the current blend position.
pub fn tempo_for(blend_pos: f32) -> f32 // Playback speed multiplier so foot strides match the character's ground speed.
pub fn blend_local_poses(base: &mut [(Vec3, Quat, Vec3)], other: &[(Vec3, Quat, Vec3)], weight: f32, mask: Option<&[bool]>,) // Blends joint transforms `(translation, rotation, scale)` with optional bone filtering.
pub fn sample_locomotion_into(rig: &engine::anim::Rig, clips: LocomotionClips<'_>, blend_pos: f32, time_idle: f32, time_loco: f32, out: &mut [(Vec3, Quat, Vec3)], scratch: &mut [(Vec3, Quat, Vec3)],) // Evaluates the base locomotion local pose into `out` using `scratch`, with zero allocations.
pub fn sample_locomotion(rig: &engine::anim::Rig, idle: Option<&pack::Clip>, walk: Option<&pack::Clip>, run: Option<&pack::Clip>, blend_pos: f32, time_idle: f32, time_loco: f32,) -> Vec<(Vec3, Quat, Vec3)> // Evaluates the base locomotion local pose (idle, walk, run blend).

humanoid/src/boat_anim.rs
pub const BOAT_ROW_CLIP: &str // Looping seated rowing pose: both hands on the oar handles, one stroke every 2 s.
pub const BOAT_MOTOR_CLIP: &str // Looping seated motor boat pose: torso turned to the tiller, right hand on the grip.

humanoid/src/car_anim.rs
pub const CAR_SIT_DRIVE_CLIP: &str // Looping seated driver pose with hands on the steering wheel.
pub const CAR_STEER_LEFT_CLIP: &str // Upper-body looping clip turning the wheel to the left (positive steer angle).
pub const CAR_STEER_RIGHT_CLIP: &str // Upper-body looping clip turning the wheel to the right (negative steer angle).
pub const CAR_GET_OUT_CLIP: &str // One-shot clip played at the exit spot when getting out of an upright car.
pub const CAR_THROWN_OUT_CLIP: &str // One-shot clip played when exiting a flipped car.
pub struct CarAnimConfig { version: u32, seat_offset: [f32; 3], seat_yaw_deg: f32, enter_fade: f32, steer_full_rad: f32, steer_rate: f32, steer_max_weight: f32, exit_fade: f32, thrown_fade: f32 } // Tuning values for car driver animations from `data/car_anim.json`.
CarAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `CarAnimConfig` from JSON text.
CarAnimConfig::load_shared() -> &'static CarAnimConfig // Loads and caches `data/car_anim.json`, falling back to defaults.
pub enum CarEvent { GotOut, ThrownOut } // One-shot transition clip emitted when the player leaves the driver's seat.
pub fn car_event_clip(event: CarEvent) -> &'static str // Returns the clip name for a car exit event.
pub fn seat_world(car_world: Mat4, cfg: &CarAnimConfig) -> Mat4 // Character world matrix for the seat from the car body's world matrix.
pub struct CarAnimState { config: CarAnimConfig, driven: bool, seated: bool, was_seated: bool, steer_rad: f32, seat_weight: f32, steer_weight: f32, last_flipped: bool, owns_layers: bool, saved_steer_layer: Option<SavedLayer>, sit_clip: &'static str } // Per-character car driver animation state machine.
CarAnimState::new() -> Self // Creates an inert state using the shared `data/car_anim.json` config.
CarAnimState::with_config(config: CarAnimConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
CarAnimState::set_sit_clip(&mut self, clip: &'static str) // Picks the seated clip (`car_sit_drive` by default; `boat_row` in a rowing boat).
CarAnimState::set_input(&mut self, seated: bool, steer: f32, flipped: bool) // seated = the player is driving; steer = car steer angle (rad, positive = left);
CarAnimState::tick(&mut self, dt: f32) -> Option<CarEvent> // Returns an event once, on the frame the player leaves the seat.
CarAnimState::is_seated(&self) -> bool // True while driven and seated in the car.
CarAnimState::steer_weight(&self) -> f32 // Signed steering blend weight in `-1..1` (positive = left, negative = right).
CarAnimState::seat_weight(&self) -> f32 // Current fade-in weight in `0..1` for the seated pose.
CarAnimState::event_fade(&self, event: CarEvent) -> f32 // Configured fade duration in seconds for a car exit event.
CarAnimState::apply_car(&mut self, layers: &mut LayerStack) // Drives `Air` with `car_sit_drive`, borrows `Crouch` for upper-body steering,
CarAnimState::release_layers(&mut self, layers: &mut LayerStack) // Restores `Air` and the borrowed steering layer when leaving the seat.

humanoid/src/clip_events.rs
pub const MAX_QUEUED_EVENTS: usize // Maximum number of undrained events buffered per animator to prevent unbounded growth.
pub struct ClipEvent { clip: String, name: String, time: f32 } // A fired animation event returned by `HumanoidAnimator::drain_events`.
pub struct EventSpan { prev: f32, next: f32, duration: f32, just_started: bool } // Time interval traversed by a clip during a single update step.
pub struct EventQueue { events: VecDeque<ClipEvent>, limit: usize } // Bounded ring queue of fired `ClipEvent`s.
EventQueue::new(limit: usize) -> Self
EventQueue::push(&mut self, event: ClipEvent)
EventQueue::drain_into(&mut self, out: &mut Vec<ClipEvent>)
pub struct ClipEventTable { by_clip: HashMap<String, Vec<EventEntry>> } // Per-clip table of timed event markers sorted chronologically.
ClipEventTable::new() -> Self
ClipEventTable::from_config_filtered<F>(cfg: &AnimConfig, mut keep_clip: F) -> Self where F: FnMut(&str) -> bool, // Builds a sorted event table from `cfg`, keeping only clips accepted by `keep_clip`.
ClipEventTable::from_config(cfg: &AnimConfig) -> Self // Builds a sorted event table from all entries in `cfg`.
ClipEventTable::add(&mut self, clip: &str, name: &str, time: f32) // Inserts a single event marker for `clip` and keeps the list sorted by time.
ClipEventTable::collect_non_looping(&self, clip_name: &str, span: EventSpan, queue: &mut EventQueue) // Emits events crossed by a non-looping clip over `span`. No allocation if clip has no events.
ClipEventTable::collect_looping(&self, clip_name: &str, span: EventSpan, queue: &mut EventQueue) // Emits events crossed by a looping clip over unwrapped `span` (handles multiple wraps).

humanoid/src/foot_ik.rs

humanoid/src/foot_ik/apply.rs
FootIkState::apply(&mut self, joints: &FootJoints, parents: &[Option<usize>], order: &[usize], local: &mut [LocalTransform], globals: &mut [Mat4],) // Moves the hips and solves both legs in `local`. Runs after all clip layers and leans.

humanoid/src/foot_ik/config.rs
pub struct FootIkConfig { version: u32, enabled: bool, ray_up: f32, ray_down: f32, foot_height: f32, max_foot_lift: f32, max_hip_drop: f32, max_foot_tilt_deg: f32, foot_rate: f32, hip_rate: f32, weight_rate: f32, swing_lift_threshold: f32, max_speed_full_weight: f32, min_weight_at_run: f32 } // Tuning values for foot placement IK loaded from `data/foot_ik.json`.
FootIkConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a [`FootIkConfig`] from JSON text.
FootIkConfig::load_shared() -> &'static FootIkConfig // Loads and caches the shared tuning from `data/foot_ik.json`.

humanoid/src/foot_ik/joints.rs
pub struct GroundHit { point: Vec3, normal: Vec3 } // World-space surface hit beneath a foot.
pub struct LegJoints { thigh: usize, shin: usize, foot: usize } // Joint indices for one leg chain (`thigh -> shin -> foot`).
pub struct FootJoints { hips: usize, left: Option<LegJoints>, right: Option<LegJoints> } // Skeleton joint indices used by foot IK.
FootJoints::from_names(names: &[&str]) -> Option<Self> // Resolves hip and leg joint indices by name, returning `None` if hips or both legs are absent.

humanoid/src/foot_ik/smoothing.rs

humanoid/src/foot_ik/solve.rs

humanoid/src/foot_ik/state.rs
pub struct FootIkState { config: FootIkConfig, active: bool, has_ground: bool, char_world: Mat4, prev_char_pos: Option<Vec3>, ground_model: [Option<GroundHit>; 2], feet: [SmoothedFoot; 2], hip_drop: f32, weight: f32, pending_dt: f32, last_probe_points: Option<[Vec3; 2]> } // Per-character smoothed foot placement IK state.
FootIkState::new() -> Self // Creates a new state using the shared `data/foot_ik.json` config.
FootIkState::with_config(config: FootIkConfig) -> Self // Creates a new state using an explicit [`FootIkConfig`].
FootIkState::probe_points(&self) -> Option<[Vec3 // World XZ points to probe next, from the feet of the last solved pose.
FootIkState::set_ground(&mut self, left: Option<GroundHit>, right: Option<GroundHit>, char_world: Mat4,) // Stores this frame's ground under each foot, plus the character transform.
FootIkState::set_active(&mut self, active: bool) // Enables or disables foot IK smoothing (false in air, on ladders, in cars, swimming, dead).
FootIkState::tick(&mut self, dt: f32, speed: f32) // Advances overall weight smoothing and records elapsed time for offset smoothing.
FootIkState::weight(&self) -> f32 // Returns the current overall foot IK weight in `[0, 1]`.

humanoid/src/full_body.rs
pub struct FullBodyOptions { speed: f32, looping: bool, hold_last: bool, fade_in: f32, fade_out: f32 } // Playback parameters for `HumanoidAnimator::play_full_body`.
FullBodyOptions::from_config(cfg: &AnimConfig) -> Self // Builds default full-body options using timings from `cfg`.
pub enum FullBodyPhase { FadingIn, Playing, Holding, FadingOut } // Lifecycle phase of an active full-body animation.
pub struct PrevFullBody { clip_name: String, clip_time: f32, duration: f32, speed: f32, looping: bool, elapsed: f32, fade_duration: f32 } // Previous full-body clip being crossfaded out into the current full-body clip.
PrevFullBody::clip_name(&self) -> &str
PrevFullBody::alpha(&self) -> f32 // Crossfade progress in 0..=1 (0 = all previous clip, 1 = all current clip).
PrevFullBody::sample_time(&self) -> f32 // Sample timestamp for `Rig::local_pose_into` without wrapping the final keyframe.
pub struct FullBodyStep { prev_time: f32, raw_next_time: f32, duration: f32, looping: bool, just_started: bool, finished: bool } // Event span and completion flag returned by `FullBodyState::advance`.
pub struct FullBodyState { clip_name: String, clip_time: f32, duration: f32, elapsed: f32, start_weight: f32, weight: f32, options: FullBodyOptions, phase: FullBodyPhase, just_started: bool, stop_fade: Option<StopFade>, prev: Option<PrevFullBody> } // Active full-body animation state, including crossfade from a previous full-body clip.
FullBodyState::start(clip_name: String, duration: f32, mut options: FullBodyOptions, previous: Option<FullBodyState>,) -> Self // Starts a new full-body clip, optionally crossfading from `previous`.
FullBodyState::clip_name(&self) -> &str
FullBodyState::weight(&self) -> f32
FullBodyState::phase(&self) -> FullBodyPhase
FullBodyState::prev(&self) -> Option<&PrevFullBody>
FullBodyState::progress(&self) -> f32 // Playback progress in 0..=1.
FullBodyState::sample_time(&self) -> f32 // Sample timestamp for `Rig::local_pose_into` without wrapping the final keyframe.
FullBodyState::begin_stop(&mut self, fade_out: Option<f32>) -> bool // Begins fading out this clip. Returns `true` if it should stop immediately.
FullBodyState::advance(&mut self, dt: f32) -> FullBodyStep // Advances playback and fades by `dt` seconds.

humanoid/src/full_body/advance.rs

humanoid/src/grip.rs

humanoid/src/grip/apply.rs

humanoid/src/grip/class.rs
pub enum GripClass { None, Pistol, Rifle, Shotgun, Melee1H, Melee2H, Spear, Bow, Rod } // Weapon class key matching `data/grips.json` and `data/stances.json`.
GripClass::from_stance(stance: StanceClass) -> Self // Maps a `StanceClass` to the corresponding `GripClass`.

humanoid/src/grip/controller.rs
pub struct GripController { class: GripClass, target: GripPose, current: GripPose, fade_rate: f32, max_fingers_rad: f32, max_thumb_rad: f32 } // Per-character procedural grip state that fades with weapon and off-hand grip changes.
GripController::new() -> Self // Creates a controller using the shared `data/grips.json` table.
GripController::with_table(table: &GripTable) -> Self // Creates a controller using an explicit `GripTable` (preferred for tests).
GripController::set_class(&mut self, class: GripClass) // Updates the target grip class from the shared table.
GripController::set_class_from_table(&mut self, class: GripClass, table: &GripTable) // Updates the target grip class from an explicit `GripTable`.
GripController::tick(&mut self, dt: f32, left_holding: bool) // Advances curl weights smoothly; left hand curls only while `left_holding` is true.
GripController::curls(&self) -> (f32, f32, f32, f32) // Returns `(right_thumb, right_fingers, left_thumb, left_fingers)` current curl weights.
GripController::apply(&self, joints: &GripJoints, local: &mut [(Vec3, Quat, Vec3)]) // Applies procedural finger/thumb curls in place to `local` pose transforms.

humanoid/src/grip/joints.rs
pub struct GripJoints { thumb_1_l: Option<usize>, thumb_2_l: Option<usize>, fingers_1_l: Option<usize>, fingers_2_l: Option<usize>, thumb_1_r: Option<usize>, thumb_2_r: Option<usize>, fingers_1_r: Option<usize>, fingers_2_r: Option<usize> } // Cached joint indices for the 8 finger/thumb bones (resolved once at init).
GripJoints::from_names(names: &[&str]) -> Self // Resolves finger joint indices from skeleton joint names.

humanoid/src/grip/table.rs
pub struct GripPose { right_thumb: f32, right_fingers: f32, left_thumb: f32, left_fingers: f32 } // Target curl fractions (`0.0..=1.0`) for each hand's thumb and fingers.
pub struct GripTable { fade_rate: f32, max_fingers_rad: f32, max_thumb_rad: f32, classes: HashMap<String, GripPose> } // Parsed grip table loaded from `data/grips.json`.
GripTable::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `grips.json` document into a `GripTable`.
GripTable::load_shared() -> &'static GripTable // Cached with `OnceLock` from `paths::repo_path("data/grips.json")`.
GripTable::for_class(&self, class: GripClass) -> GripPose // Returns the configured grip pose for `class`, or all zeros if missing.

humanoid/src/hand_goals.rs
pub struct HandGoals { left: Vec3, right: Vec3 } // Where the two hands should be, in model space.
pub struct ArmJoints { shoulder: usize, upper: usize, fore: usize, hand: usize } // Joint indices of one arm: shoulder, upper arm, forearm, hand.
pub fn arm_joints(names: &[&str]) -> Option<[ArmJoints // The joints of both arms `[left, right]`, or `None` when the skeleton lacks one of them.
pub struct GripPoints { left: [f32; 3], right: [f32; 3] } // One grip point pair, in model space.
GripPoints::goals(&self) -> HandGoals // The pair as hand goals.
pub struct HandGripConfig { bike: GripPoints, horse: GripPoints, guns: HashMap<String, [f32; 3]> } // The grip numbers of each riding vehicle (`data/hand_grips.json`).
HandGripConfig::gun_stock(&self, class: &str) -> Option<Vec3> // The right-hand stock point of a gun class (`pistol`, `rifle`, `shotgun`), if any.
HandGripConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses the grip numbers from JSON text.
HandGripConfig::load_shared() -> &'static HandGripConfig // Loads and caches `data/hand_grips.json`, falling back to the defaults.
pub fn fill_globals(parents: &[Option<usize>], order: &[usize], local: &[(Vec3, Quat, Vec3)], globals: &mut Vec<Mat4>) // Runs forward kinematics for the local pose into `globals` (model space).
pub struct GunPose { stock: Vec3, hold_pos: Vec3, hold_rot_deg: Vec3, off: Vec3 } // A gun in both hands (F2-GUN): where the right hand holds it and how the weapon sits in that hand.
pub fn apply_gun_hands(parents: &[Option<usize>], order: &[usize], local: &mut [(Vec3, Quat, Vec3)], arms: &[ArmJoints // Solves both arms for a gun: the right hand goes to the stock point, then the left hand goes to the
pub fn apply_hand_goals(parents: &[Option<usize>], order: &[usize], local: &mut [(Vec3, Quat, Vec3)], arms: &[ArmJoints // Solves both arms so the hands reach `goals`. Shoulders do not move, so one forward pass serves both.
pub fn hand_points(arms: &[ArmJoints // The hand joints' model-space positions `[left, right]` after the pose has been solved.

humanoid/src/ik.rs
pub const LEFT_ELBOW_POLE: Vec3 // Direction vector for the left elbow pole (bending down and outward to the left).
pub fn solve_two_bone_ik(shoulder: Vec3, target: Vec3, l1: f32, l2: f32, pole_dir: Vec3,) -> Vec3 // Solves 2-bone analytical IK for a 2-segment limb (shoulder -> elbow -> wrist).
pub fn bone_rotation_from_dir(dir: Vec3, normal: Vec3) -> Quat // Constructs a rotation quaternion aligning local +Y with `dir` and local +Z with `normal`.
pub fn parent_first_order(parents: &[Option<usize>]) -> Vec<usize> // Computes parent-first topological order for evaluating skeleton transforms.
pub fn forward_kinematics(parents: &[Option<usize>], order: &[usize], local: &[(Vec3, Quat, Vec3)], out: &mut [Mat4],) // Computes model-space forward kinematics matrices for joints given local transforms.
pub fn apply_two_hand_left_grip_ik(parents: &[Option<usize>], order: &[usize], local: &mut [(Vec3, Quat, Vec3)], rig: &Rig, hold_pos: Vec3, hold_rot: Vec3, off_hand_grip: Vec3,) // Solves 2-bone IK for the left arm so `hand_L` grips the weapon's off-hand grip point.

humanoid/src/incline.rs
pub const STAIRS_UP_CLIP: &str // Lower-body looping clip played while walking up stairs or steep slopes.
pub const STAIRS_DOWN_CLIP: &str // Lower-body looping clip played while walking down stairs or steep slopes.
pub struct InclineConfig { version: u32, min_grade: f32, full_grade: f32, min_speed: f32, grade_smoothing: f32, weight_rate: f32, max_weight: f32, teleport_distance: f32, tempo_ref_speed: f32 } // Tuning values for stairs and steep-slope leg blends from `data/incline.json`.
InclineConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses an `InclineConfig` from JSON text.
InclineConfig::load_shared() -> &'static InclineConfig // Loads and caches `data/incline.json`, falling back to defaults.
pub struct InclineState { config: InclineConfig, driven: bool, position: Vec3, last_pos: Option<Vec3>, on_floor: bool, grade: f32, signed_weight: f32, horiz_speed: f32, owns_air: bool } // Smoothed ground-grade and stairs blend state.
InclineState::new() -> Self // Creates an inert state using the shared `data/incline.json` config.
InclineState::with_config(config: InclineConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
InclineState::set_input(&mut self, position: Vec3, on_floor: bool) // The character's world position and whether it is on the ground this frame.
InclineState::tick(&mut self, dt: f32) // Advances smoothed grade and incline blend weights by `dt` seconds.
InclineState::grade(&self) -> f32 // Smoothed signed ground grade (+ uphill, - downhill).
InclineState::up_weight(&self) -> f32 // Uphill stairs blend weight in `0..=maxWeight` (mutually exclusive with `down_weight`).
InclineState::down_weight(&self) -> f32 // Downhill stairs blend weight in `0..=maxWeight` (mutually exclusive with `up_weight`).
InclineState::tempo(&self, speed: f32) -> f32 // Playback speed for the stairs clip scaled to `speed` (0 when not driven).
InclineState::wants_incline(&self) -> bool // True while a non-negligible stairs blend weight is active.
InclineState::apply_air(&mut self, layers: &mut LayerStack) // Blends `stairs_up` or `stairs_down` onto the lower body using the idle `Air` layer.
InclineState::release_air(&mut self, layers: &mut LayerStack) // Restores the `Air` layer to full-body jump defaults when incline releases it.

humanoid/src/ladder_anim.rs
pub const LADDER_CLIMB_CLIP: &str // Looping rung-by-rung climb clip driven by vertical distance climbed.
pub const LADDER_ENTER_BOTTOM_CLIP: &str // One-shot clip when stepping onto the bottom of a ladder.
pub const LADDER_EXIT_TOP_CLIP: &str // One-shot clip when stepping off the top onto the deck.
pub const LADDER_ENTER_TOP_CLIP: &str // One-shot clip when stepping down onto the ladder from the deck.
pub const LADDER_EXIT_BOTTOM_CLIP: &str // One-shot clip when stepping off the bottom onto the ground.
pub struct LadderAnimConfig { version: u32, metres_per_cycle: f32, teleport_distance: f32, enter_bottom_seconds: f32, exit_top_seconds: f32, enter_top_seconds: f32, exit_bottom_seconds: f32, fade: f32 } // Tuning values for ladder animations from `data/ladder_anim.json`.
LadderAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `LadderAnimConfig` from JSON text.
LadderAnimConfig::load_shared() -> &'static LadderAnimConfig // Loads and caches `data/ladder_anim.json`, falling back to defaults.
pub enum LadderEvent { EnterBottom, ExitTop, EnterTop, ExitBottom } // One-shot transition clip triggered when mounting or dismounting a ladder.
pub fn ladder_event_clip(event: LadderEvent) -> &'static str // Returns the clip name for a ladder mount/dismount event.
pub fn is_ladder_clip(name: &str) -> bool // True if `name` is one of the ladder animation clips.
pub struct LadderAnimState { config: LadderAnimConfig, driven: bool, active: bool, on_rungs: bool, y: f32, was_active: bool, was_on_rungs: bool, has_y: bool, last_y: f32, climbed_distance: f32, last_dir: i8, owns_air: bool } // Per-character ladder animation state machine.
LadderAnimState::new() -> Self // Creates an inert state using the shared `data/ladder_anim.json` config.
LadderAnimState::with_config(config: LadderAnimConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
LadderAnimState::set_input(&mut self, active: bool, on_rungs: bool, y: f32) // Feeds ladder state: `active` = game climb active, `on_rungs` = hands on
LadderAnimState::tick(&mut self, dt: f32) -> Option<LadderEvent> // Advances ladder state by `dt` seconds and returns at most one event per tick.
LadderAnimState::is_on_ladder(&self) -> bool // True while active on the ladder (including the top step-in/step-off paths).
LadderAnimState::climb_time(&self, clip_length: f32) -> f32 // Clip time for `ladder_climb` from the climbed distance (wraps; reverses when climbing down).
LadderAnimState::event_seconds(&self, event: LadderEvent) -> f32 // Target playback duration in seconds for a ladder transition event.
LadderAnimState::event_speed(&self, event: LadderEvent, clip_duration: f32) -> f32 // Playback speed for an event clip so it completes in its configured `*Seconds`.
LadderAnimState::fade(&self) -> f32 // Fade-in and fade-out duration for ladder transition clips.
LadderAnimState::apply_ladder(&mut self, layers: &mut LayerStack, clip_length: f32) // Drives the full-body `Air` layer with `ladder_climb` locked to `climb_time()`.
LadderAnimState::suppress_upper(&self, layers: &mut LayerStack) // Fades upper-body weapon stance, aim and posture additive layers to zero.
LadderAnimState::release_air(&mut self, layers: &mut LayerStack) // Restores the `Air` layer defaults when leaving the ladder.

humanoid/src/layers.rs
pub enum LayerId { Locomotion, Air, Crouch, Stance, Aim, Action, Additive, FullBody } // Fixed evaluation order of layers in the humanoid animation pipeline.
pub enum LayerBlend { Override, Additive } // How a layer combines its sampled pose with the accumulated pose below it.
pub struct AnimLayer { id: LayerId, mask: MaskId, blend: LayerBlend, weight: f32, target: f32, rate: f32, clip: Option<String>, time: f32, speed: f32, looping: bool } // State of a single animation layer.
pub struct LayerStack { layers: [AnimLayer; LayerId::COUNT] } // Fixed-order stack of `AnimLayer`s updated in place without frame allocations.
LayerStack::new(cfg: &AnimConfig) -> Self // Constructs the default humanoid layer stack from `cfg`.
LayerStack::get(&self, id: LayerId) -> &AnimLayer
LayerStack::get_mut(&mut self, id: LayerId) -> &mut AnimLayer
LayerStack::set_clip(&mut self, id: LayerId, clip: Option<&str>) // Sets the clip name for `id`, only allocating when the name actually changes.
LayerStack::advance(&mut self, dt: f32) // Advances all layer clocks and exponentially smooths weights for layers with `rate > 0`.

humanoid/src/lib.rs
pub mod action
pub mod aim
pub mod airborne
pub mod anim_config
pub mod animator
pub mod blend
pub mod clip_events
pub mod full_body
pub mod grip
pub mod incline
pub mod ik
pub mod layers
pub mod mask
pub mod motion
pub mod foot_ik
pub mod pose_buffer
pub mod posture
pub mod ladder_anim
pub mod action_anim
pub mod boat_anim
pub mod car_anim
pub mod hand_goals
pub mod ride_anim
pub mod swim
pub mod stance
pub mod swing
pub mod weapon
pub mod wound_anim

humanoid/src/mask.rs
pub enum MaskId { Full, Upper, Lower, Spine, Arms, LeftArm, RightArm, Head } // Predefined anatomical regions for masked pose blending.
pub struct BoneMasks { weights: [Vec<f32>; MaskId::COUNT] } // Per-skeleton table of 0.0..=1.0 bone weights for every `MaskId`.
BoneMasks::new(joint_names: &[&str]) -> Self // Builds weight arrays matching the joint order of `joint_names`.
BoneMasks::weights(&self, id: MaskId) -> &[f32] // Returns the per-joint weight slice (0.0..=1.0) for `id`.

humanoid/src/motion.rs

humanoid/src/motion/blend_list.rs

humanoid/src/motion/config.rs
pub struct MotionConfig { version: u32, direction_rate: f32, strafe_speed_scale: f32, back_speed_scale: f32, min_move_speed: f32, lean_max_deg: f32, lean_per_rad_per_sec: f32, lean_rate: f32, accel_lean_deg: f32, accel_lean_per_mps2: f32, stop_settle_deg: f32, turn_in_place_deg_per_sec: f32, turn_step_rate: f32, max_yaw_rate_rad: f32 } // Tuning values for directional movement, leaning and turn-in-place from `data/motion.json`.
MotionConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `MotionConfig` from JSON text.
MotionConfig::load_shared() -> &'static MotionConfig // Loads and caches the shared `data/motion.json` config, falling back to defaults.

humanoid/src/motion/direction.rs
pub struct DirectionWeights { forward: f32, back: f32, left: f32, right: f32 } // Normalized 4-way movement weights in body-local space.
pub fn direction_weights(local_move: Vec2) -> DirectionWeights // Converts a body-local movement vector (`x` = right, `y` = forward) to 4-way weights summing to 1.
pub fn local_velocity(velocity: Vec3, yaw: f32) -> Vec2 // Converts world velocity to body-local velocity (`x` = right, `y` = forward).

humanoid/src/motion/joints.rs
pub struct MotionJoints { hips: Option<usize>, spine: Option<usize>, chest: Option<usize> } // Skeleton joint indices used by procedural body lean.
MotionJoints::from_names(names: &[&str]) -> Self // Resolves `hips`, `spine` and `chest` indices from skeleton joint names.
pub struct MotionClips<'a> { walk_back: Option<&'a Clip>, run_back: Option<&'a Clip>, strafe_l: Option<&'a Clip>, strafe_r: Option<&'a Clip>, run_strafe_l: Option<&'a Clip>, run_strafe_r: Option<&'a Clip>, turn_l: Option<&'a Clip>, turn_r: Option<&'a Clip> } // Borrowed references to the 8 directional movement and turn-in-place clips.
MotionClips<'a>::from_map(clips: &'a HashMap<String, Clip>) -> Self // Looks up the 8 directional and turn clips from an animator's clip map.

humanoid/src/motion/lean.rs
MotionState::apply_lean(&self, joints: &MotionJoints, local: &mut [LocalTransform]) // Adds the procedural turn and acceleration lean on hips, spine and chest.

humanoid/src/motion/legs.rs
MotionState::apply_legs(&self, rig: &Rig, clips: &MotionClips<'_>, time_loco: f32, run_fraction: f32, lower_mask: &[f32], local: &mut [LocalTransform], scratch: &mut [LocalTransform],) // Blends the directional and turn clips over the lower body in `local`.

humanoid/src/motion/state.rs
pub struct MotionState { config: MotionConfig, has_input: bool, initialized: bool, input_velocity: Vec3, input_yaw: f32, prev_yaw: f32, prev_local_vel: Vec2, recent_speed: f32, weights: DirectionWeights, turn_amount: f32, lean_roll_deg: f32, lean_pitch_deg: f32, stop_settle: f32 } // Smoothed directional movement, turn-in-place and lean controller.
MotionState::new() -> Self // Creates an inactive motion state using the shared `data/motion.json` config.
MotionState::with_config(config: MotionConfig) -> Self // Creates an inactive motion state with an explicit config.
MotionState::set_input(&mut self, velocity: Vec3, yaw: f32) // Call once per rendered frame. Until this is called the state has no effect.
MotionState::tick(&mut self, dt: f32, on_floor: bool) // Advances smoothed direction weights, leaning, stop settle and turn-in-place state.
MotionState::weights(&self) -> DirectionWeights // Returns the smoothed 4-way movement weights.
MotionState::directional_amount(&self) -> f32 // Returns non-forward directional blend amount (0 when moving straight forward or idle).
MotionState::turn_amount(&self) -> f32 // Returns turn-in-place amount in `-1..=1` (positive = left, negative = right).
MotionState::lean_roll_deg(&self) -> f32 // Returns turn bank lean in degrees (positive leans left, negative leans right).
MotionState::lean_pitch_deg(&self) -> f32 // Returns forward/back lean in degrees (positive leans forward, negative leans back).
MotionState::tempo_scale(&self) -> f32 // Returns stride tempo correction for backward and sideways movement (1.0 for forward/idle).

humanoid/src/pose_buffer.rs
pub struct PosePool { buffers: Vec<Vec<LocalTransform>>, joint_count: usize } // Fixed pool of reusable local-pose buffers to avoid per-frame allocations.
PosePool::new(joint_count: usize, buffers: usize) -> Self // Allocates `buffers` (at least 1) pose buffers sized for `joint_count` joints.
PosePool::resize(&mut self, joint_count: usize) // Resizes all buffers when the target skeleton's joint count changes.
PosePool::get_mut(&mut self, index: usize) -> &mut [LocalTransform] // Returns a mutable slice to buffer `index`.
PosePool::pair_mut(&mut self, first: usize, second: usize,) -> (&mut [LocalTransform], &mut [LocalTransform]) // Returns two disjoint mutable pose slices `(first, second)`.
PosePool::triple_mut(&mut self,) -> (&mut [LocalTransform], &mut [LocalTransform], &mut [LocalTransform]) // Returns three disjoint mutable pose slices for multi-buffer blending.
pub fn blend_pose_masked(base: &mut [LocalTransform], over: &[LocalTransform], weight: f32, mask: &[f32],) // Blends `over` onto `base` with `weight * mask[i]`, taking the shortest quaternion arc.
pub fn add_pose_masked(base: &mut [LocalTransform], delta: &[LocalTransform], rest: &[LocalTransform], weight: f32, mask: &[f32],) // Adds the difference `(delta - rest)` onto `base` scaled by `weight * mask[i]`.

humanoid/src/posture.rs
pub const CROUCH_WALK_CLIP: &str // Clip played on the `Aim` layer while the player crouch-walks (lower body only).
pub const SPRINT_CLIP: &str // Full-body sprint cycle, played on the `Crouch` layer while sprinting.
pub const SPRINT_ARMS_WEAPON_CLIP: &str // Upper-body clip holding a weapon low across the chest while sprinting.
pub const TIRED_BREATH_CLIP: &str // Small hunch and chest heave added on top of any pose by the `Additive` layer.
pub const CATCH_BREATH_CLIP: &str // One-shot bent-over breathing pose after a sprint that ran out of stamina.
pub struct PostureConfig { version: u32, crouch_walk_start_speed: f32, crouch_walk_full_speed: f32, crouch_walk_blend_rate: f32, crouch_walk_natural_speed: f32, crouch_walk_min_playback: f32, crouch_walk_max_playback: f32, sprint_min_speed: f32, sprint_blend_rate: f32, tired_stamina_enter: f32, tired_stamina_exit: f32, tired_blend_rate: f32, tired_breath_weight: f32, catch_breath_stamina: f32, catch_breath_seconds: f32, catch_breath_fade_in: f32, catch_breath_fade_out: f32, catch_breath_blend_rate: f32, catch_breath_max_speed: f32 } // Tuning values for crouch walk, sprint and tired behaviour from `data/posture.json`.
PostureConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `PostureConfig` from JSON text.
PostureConfig::load_shared() -> &'static PostureConfig // Loads and caches `data/posture.json`, falling back to defaults.
PostureConfig::crouch_walk_playback(&self, speed: f32) -> f32 // Playback speed of the crouch walk cycle so the feet follow `speed`.
pub struct PostureState { config: PostureConfig, driven: bool, speed: f32, crouching: bool, sprinting: bool, stamina: f32, was_sprinting: bool, tired_on: bool, crouch_walk: f32, sprint: f32, tired: f32, catch_active: bool, catch_time: f32, catch_weight: f32, owns_crouch: bool, owns_aim: bool, owns_breath: bool } // Crouch walk, sprint, tired breathing and catch-breath state.
PostureState::new() -> Self // Creates an inert state using the shared `data/posture.json` config.
PostureState::with_config(config: PostureConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
PostureState::set_input(&mut self, speed: f32, crouching: bool, sprinting: bool, stamina_frac: f32) // Feeds this frame's movement. Until this is called the state is inert and the
PostureState::is_driven(&self) -> bool // True once `set_input` has been called at least once.
PostureState::tick(&mut self, dt: f32) // Advances all posture weights and catch-breath timers by `dt` seconds.
PostureState::crouch_walk_weight(&self) -> f32 // Crouch walk blend (0 = crouch idle, 1 = full crouch walk) by speed.
PostureState::sprint_weight(&self) -> f32 // Sprint body blend, only above the sprint speed threshold.
PostureState::tired_weight(&self) -> f32 // Tired fraction (hunched, heavy breathing) from the stamina hysteresis.
PostureState::catch_breath_weight(&self) -> f32 // Catch-breath blend (hands toward knees after a tired sprint).
PostureState::catch_breath_active(&self) -> bool // True while the catch-breath clip is playing its 2 s.
PostureState::apply(&mut self, layers: &mut LayerStack, armed: bool) // Writes this frame's clip choices and weights into the existing layers.

humanoid/src/ride_anim.rs
pub const RIDE_IDLE_CLIP: &str // Seated, reins held low, breathing sway (2.0 s loop).
pub const RIDE_WALK: &str // Seated, hips rocking with the walk (1.0 s loop).
pub const RIDE_TROT: &str // Sitting trot, 2 bounces per loop (0.7 s loop).
pub const RIDE_GALLOP: &str // Forward lean, legs gripping (0.5 s loop).
pub const RIDE_MOUNT: &str // Standing on the left side, swinging the right leg over and sitting (1.0 s, no loop).
pub const RIDE_DISMOUNT: &str // Swinging the right leg back over, standing on the left side (1.2 s, no loop).
pub fn ride_clip_for(gait_clip: &str) -> &'static str // The rider clip for a horse gait clip name ("idle", "walk", "trot", "gallop").
pub enum RideUpperAction { None, AimPistol, Swing1h } // Shooting or swinging from the saddle, played on the upper body over the riding clip (R53-04).
pub const RIDE_AIM_PISTOL: &str // One-handed pistol aim from the saddle (1.0 s loop, upper body only).
pub const RIDE_SWING_1H: &str // One-handed swing from the saddle (0.6 s, one shot, upper body only).
pub fn ride_upper_clip_for(action: RideUpperAction) -> Option<&'static str> // The upper-body clip for an action, or `None` when the rider uses no upper-body clip.

humanoid/src/stance.rs
pub enum StanceClass { Pistol, Rifle, Shotgun, Melee1H, Melee2H, Spear, Bow, Rod } // Broad weapon holding category mapped from `data/stances.json`.
pub struct HoldTransform { pos: Vec3, rot_deg: Vec3 } // Weapon grip position and Euler rotation (in degrees) relative to `WeaponMount`.
pub struct StanceDef { class: StanceClass, ready_clip: String, aim_clip: Option<String>, left_hand_grip: bool, grip_when_aiming: bool, ready_hold: HoldTransform, aim_hold: HoldTransform, off_hand_grip: Option<Vec3> } // Resolved stance definition for a single weapon id.
pub struct StanceTable { ready_rate: f32, aim_rate: f32, ik_rate: f32, weapons: HashMap<String, StanceDef> } // Parsed weapon stance definitions and blend rates from `data/stances.json`.
StanceTable::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `stances.json` document into per-weapon `StanceDef` entries.
StanceTable::load_shared() -> &'static StanceTable // Cached with `OnceLock` from `paths::repo_path("data/stances.json")`.
StanceTable::for_weapon(&self, weapon: &str) -> Option<&StanceDef>
StanceTable::ready_rate(&self) -> f32
StanceTable::aim_rate(&self) -> f32
StanceTable::ik_rate(&self) -> f32
pub struct StanceController { current: Option<StanceDef>, aiming: bool, ready_weight: f32, aim_weight: f32, left_ik_weight: f32 } // Per-character weapon stance and aim blend state machine.
StanceController::new() -> Self
StanceController::set_weapon(&mut self, def: Option<&StanceDef>) // Switches the active weapon stance. When the definition changes, the new stance
StanceController::set_aiming(&mut self, aiming: bool) // Requests aiming. Ignored when no stance is active or the stance has no `aim_clip`.
StanceController::is_aiming(&self) -> bool
StanceController::tick(&mut self, dt: f32, rates: (f32, f32, f32), action_active: bool) // Advances ready, aim, and left-hand IK blend weights with frame-rate independent smoothing.
StanceController::ready_clip(&self) -> Option<&str>
StanceController::aim_clip(&self) -> Option<&str>
StanceController::ready_weight(&self) -> f32
StanceController::aim_weight(&self) -> f32
StanceController::left_ik_weight(&self) -> f32
StanceController::hold(&self) -> HoldTransform // Returns the weapon hold transform blended from `ready_hold` to `aim_hold` by `aim_weight`.
StanceController::off_hand_grip(&self) -> Option<Vec3>

humanoid/src/swim.rs
pub const WADE_WALK_CLIP: &str // Lower-body wading loop played while walking through shallow-to-chest water.
pub const SWIM_TREAD_CLIP: &str // Full-body upright treading loop played in deep water when slow or still.
pub const SWIM_FORWARD_CLIP: &str // Full-body breaststroke loop played in deep water while moving.
pub const SWIM_TIRED_CLIP: &str // Full-body struggling treading loop played in deep water when stamina is low.
pub const SWIM_CLIMB_OUT_CLIP: &str // One-shot full-body climb-out clip played when leaving deep water.
pub struct SwimAnimConfig { version: u32, wade_min_depth: f32, wade_full_depth: f32, swim_move_speed: f32, swim_full_speed: f32, tired_stamina: f32, blend_rate: f32, climb_out_seconds: f32 } // Tuning values for wading and swimming animations from `data/swim_anim.json`.
SwimAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `SwimAnimConfig` from JSON text.
SwimAnimConfig::load_shared() -> &'static SwimAnimConfig // Loads and caches `data/swim_anim.json`, falling back to defaults.
pub enum WaterPhase { Dry, Wading, Treading, Swimming, Tired } // High-level water animation phase.
pub struct SwimState { config: SwimAnimConfig, driven: bool, depth: f32, swimming: bool, speed: f32, stamina: f32, was_swimming: bool, tired_on: bool, moving_on: bool, phase: WaterPhase, wade_weight: f32, air_owner: AirOwner } // Water animation state machine with hysteresis and smoothed wading weight.
SwimState::new() -> Self // Creates an inert state using the shared `data/swim_anim.json` config.
SwimState::with_config(config: SwimAnimConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
SwimState::set_input(&mut self, depth: f32, swimming: bool, speed: f32, stamina_frac: f32) // Feeds water depth above the feet (0 on land), deep-water flag, horizontal speed
SwimState::tick(&mut self, dt: f32) -> bool // Advances phase and smoothed weights by `dt` seconds.
SwimState::phase(&self) -> WaterPhase // Current water phase.
SwimState::is_swimming(&self) -> bool // True while in deep water (`Treading`, `Swimming`, or `Tired`).
SwimState::swim_clip(&self) -> Option<&'static str> // Clip to play on the `Air` layer while swimming, or `None` when not swimming.
SwimState::swim_tempo(&self) -> f32 // Playback speed for `swim_forward` scaled from horizontal speed (0 when not driven).
SwimState::wade_weight(&self) -> f32 // Smoothed wading blend in `0..=1` by water depth between `wadeMinDepth` and `wadeFullDepth`.
SwimState::wants_wade(&self) -> bool // True while the smoothed wading weight is still visible on the legs.
SwimState::climb_out_fades(&self) -> (f32, f32) // Short fade times for the climb-out full-body clip derived from `blendRate`.
SwimState::climb_out_speed(&self, clip_duration: f32) -> f32 // Playback speed for `swim_climb_out` to match `climbOutSeconds`.
SwimState::apply_swim(&mut self, layers: &mut LayerStack) // Drives the full-body `Air` layer with the active deep-water swimming clip.
SwimState::apply_wade(&mut self, layers: &mut LayerStack) // Blends `wade_walk` onto the lower body using the idle `Air` layer while grounded.
SwimState::release_air(&mut self, layers: &mut LayerStack) // Restores the `Air` layer to full-body jump defaults when water releases it.

humanoid/src/swing.rs
pub fn swing_spine_pitch_deg(t: f32) -> f32 // Returns the spine pitch angle in degrees for the two-handed swing at time `t`.
pub fn swing_spine_yaw_deg(t: f32) -> f32 // Returns the spine yaw angle in degrees for the two-handed swing at time `t`.
pub fn swing_head_roll_deg(t: f32) -> f32 // Returns the head roll angle in degrees for the two-handed swing at time `t`.
pub struct SwingPose { spine: Quat, chest: Quat, neck: Quat, head: Quat, upper_arm_r: Quat, forearm_r: Quat, hand_r: Quat } // Evaluated upper-body joint rotations for the two-handed swing.
pub fn evaluate_two_hand_swing(t: f32) -> SwingPose // Evaluates joint rotations for the two-handed swing at clip time `t` (0..=0.70 s).
pub fn apply_two_hand_swing_pose(rig: &Rig, local: &mut [(Vec3, Quat, Vec3)], t: f32, weight: f32,) // Applies the two-handed swing pose onto `local` joint transforms with weight `weight`.

humanoid/src/weapon.rs
pub const HAND_GRIP_OFFSET: Vec3 // Standard grip offset on `hand_R` from `WeaponMounts.HandGripOffset`.
pub const HAND_GRIP_ROT_DEG: Vec3 // Standard grip rotation in degrees from `WeaponMounts.HandGripRotation`.
pub const REST_POSE_DEG: Vec3 // Melee / weapon mount rest pose in degrees from `MeleeHandler.RestPose`.
pub fn weapon_hand_offset(hold_pos: Vec3, hold_rot_deg: Vec3) -> Mat4 // Local transformation matrix from `hand_R` joint space to weapon origin.
pub fn weapon_hold_for(weapon: &str) -> (Vec3, Vec3) // Returns the (position, rotation_deg) hold offset for a weapon id from `data/weapons.json`.
pub const TWO_HANDED_WEAPONS: &[&str] // Two-handed weapon identifiers. Must equal the `twoHanded` ids in data/weapons.json;
pub fn is_two_handed(weapon: &str) -> bool // Returns true if the weapon is two-handed (same list as data/weapons.json `twoHanded`).
pub fn off_hand_grip_for(weapon: &str) -> Option<Vec3> // Returns the model-space off-hand grip offset (`grip_L`) for a two-handed weapon.
pub fn weapon_world_matrix(char_world: Mat4, rig: &Rig, skin: &[Mat4], hand_joint: usize, hold_pos: Vec3, hold_rot_deg: Vec3,) -> Mat4 // Computes the world-space transform of a weapon model held in hand_R.
pub fn weapon_world_matrix_named(char_world: Mat4, rig: &Rig, skin: &[Mat4], hand_joint: usize, weapon_name: &str,) -> Mat4 // Convenience function to compute weapon world matrix using default hold offsets.

humanoid/src/wound_anim.rs
pub const LIMP_WALK_CLIP: &str // Looping limp walk clip (applied to `MaskId::Lower`).
pub const HOLD_SIDE_CLIP: &str // Looping upper-body clip holding the left hand against the side (`MaskId::LeftArm`).
pub const DROOP_CLIP: &str // Looping hunched pose used for low-health spine droop (`MaskId::Spine`).
pub struct WoundAnimConfig { version: u32, limp_threshold: f32, hold_side_threshold: f32, droop_threshold: f32, limp_weight: f32, hold_side_weight: f32, droop_weight: f32, limp_min_speed: f32, limp_full_speed: f32, blend_rate: f32, fade_out_rate: f32 } // Tuning values for wounded body language from `data/wound_anim.json`.
WoundAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `WoundAnimConfig` from JSON text.
WoundAnimConfig::load_shared() -> &'static Self // Loads and caches `data/wound_anim.json`, falling back to defaults.
pub struct WoundContext { speed: f32, crouching: bool, sprinting: bool, swimming: bool, on_ladder: bool, in_car: bool, full_body: bool, using_arms: bool, dying: bool } // Per-frame context used to suppress wounds during incompatible states.
pub struct WoundAnimState { config: WoundAnimConfig, driven: bool, health: f32, limp_weight: f32, hold_side_weight: f32, droop_weight: f32, limp_time: f32, hold_side_time: f32, droop_time: f32 } // Smoothed wound animation weights and clip clocks.
WoundAnimState::new() -> Self // Creates an inert state using the shared `data/wound_anim.json` config.
WoundAnimState::with_config(config: WoundAnimConfig) -> Self // Creates an inert state with an explicit config (preferred for tests).
WoundAnimState::set_health(&mut self, frac: f32) // Feeds the player's current health fraction in `0.0..=1.0`.
WoundAnimState::is_driven(&self) -> bool // True once `set_health` has been called at least once.
WoundAnimState::limp_weight(&self) -> f32
WoundAnimState::hold_side_weight(&self) -> f32
WoundAnimState::droop_weight(&self) -> f32
WoundAnimState::tick(&mut self, dt: f32, ctx: WoundContext) // Advances wound weights and clip clocks by `dt` seconds.
WoundAnimState::apply(&self, rig: &Rig, clips: &HashMap<String, Clip>, masks: &BoneMasks, base: &mut [LocalTransform], scratch: &mut [LocalTransform],) // Blends active wound clips onto `base` using `scratch`.
