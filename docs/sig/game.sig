game/src/camera_rig.rs
pub const MOUSE_SENSITIVITY: f32
pub const MIN_ZOOM: f32
pub const MAX_ZOOM: f32
pub const DEFAULT_ZOOM: f32
pub const ZOOM_STEP: f32
pub const TRANSITION_DURATION: f32
pub const STANDING_EYE_HEIGHT: f32
pub const CROUCH_EYE_HEIGHT: f32
pub const EYE_HEIGHT_LERP_SPEED: f32
pub const AIM_TRANSITION_TIME: f32
pub const THIRD_PERSON_AIM_FOV: f32
pub const FIRST_PERSON_AIM_FOV: f32
pub const DEFAULT_FOV: f32
pub const AIM_SPRING_LENGTH: f32
pub const SHOULDER_OFFSET: f32
pub const SHOULDER_RAISE: f32
pub const SHOULDER_LERP_RATE: f32
pub const SPRING_MARGIN: f32
pub const CAMERA_BODY_HIDE_M: f32 // Below this spring length (a wall close behind the camera) the on-foot body is not drawn.
pub fn pulled_spring_length(full: f32, wall_distance: Option<f32>) -> f32 // Spring length after the wall pull-in. `wall_distance` is the raycast hit distance from the
pub fn body_hidden(spring_length: f32) -> bool // True when the spring is pulled in so far that the camera would sit inside the player's body.
pub struct CameraRig { yaw: f32, pitch: f32, is_first_person: bool, aiming: bool, aim_blend: f32, stored_zoom: f32, current_spring_length: f32, eye_height: f32, shoulder_offset: Vec2, fov: f32, kick_pitch_deg: f32, kick_yaw_deg: f32 } // Orbiting third-person / first-person camera rig, ported from Godot's CameraRig.cs.
CameraRig::new() -> Self
CameraRig::update(&mut self, actions: &Actions, crouching: bool, dt: f32) // Updates camera rotation, zoom, aiming blend, and transitions.
CameraRig::spring_length_at(&self, player_position: &Vec3, physics: &PhysicsWorld) -> f32 // The spring length the camera really uses: the full length, or less when a wall is behind it.
CameraRig::camera(&self, player_position: &Vec3, physics: &PhysicsWorld) -> Camera // Computes the camera transformation and handles spring-arm raycast pull-in against the physics world.
CameraRig::apply_kick(&self, cam: &mut Camera) // Applies the visual-only recoil kick (`kick_pitch_deg`, `kick_yaw_deg`) to `cam`.
CameraRig::camera_with_kick(&self, player_position: &Vec3, physics: &PhysicsWorld) -> Camera // Computes the camera transform with visual-only recoil kick applied.

game/src/input.rs
pub struct InputBindings { move_forward: KeyCode, move_back: KeyCode, move_left: KeyCode, move_right: KeyCode, jump: KeyCode, sprint: KeyCode, crouch: KeyCode, toggle_camera: KeyCode, aim_button: MouseButton, look_left: KeyCode, look_right: KeyCode, look_up: KeyCode, look_down: KeyCode } // Rebindable key and button bindings, matching Godot's `project.godot` default physical keys.
InputBindings::from_keybindings(kb: &crate::keybinds::KeyBindings) -> Self // Builds `InputBindings` from user-configured `KeyBindings`.
pub fn actions_from_input(input: &Input, bindings: &InputBindings) -> Actions // Builds actions for the current frame from engine input and the specified key bindings.
pub const KEYBOARD_LOOK_SPEED_DEG: f32 // Keyboard camera turn speed in degrees per second at mouse sensitivity 1.0.
pub fn keyboard_look_delta(left: bool, right: bool, up: bool, down: bool, dt: f32,) -> (f32, f32) // Calculates look delta in mouse-pixel units from held arrow/look keys and frame delta `dt`.

game/src/keybinds/actions.rs
pub struct BindableAction { action: &'static str, label: &'static str, section: &'static str, default_code: u32, default_key: KeyCode, default_shift: bool } // One action the player can rebind. Section is the group name shown in the Controls list.
pub const KEYBINDS_ALL_ACTIONS: &[BindableAction] // All 33 gameplay actions that support key rebinding.
pub fn find_action(action: &str) -> Option<&'static BindableAction> // Looks up an action definition by its action identifier.

game/src/keybinds/keycode_map.rs
pub const KEYBINDS_SHIFT_MASK: u32 // Godot's Shift modifier bit (KeyModifierMask.ShiftKey = 1 << 25).
pub const KEYBINDS_CODE_MASK: u32 // Mask for the key code without the Shift bit.
pub fn godot_code_to_key(code: u32) -> Option<(KeyCode, bool)> // Maps a Godot integer key code (with optional ShiftMask bit) to winit `KeyCode` and a shift flag.
pub fn key_to_godot_code(key: KeyCode, shift: bool) -> Option<u32> // Maps a winit `KeyCode` and optional shift flag to a Godot integer key code.
pub fn describe_godot_code(code: u32) -> String // Text representation for a Godot key code, such as "E", "Shift+G" or "Space".

game/src/keybinds/mod.rs
pub struct KeyBindings { current: HashMap<String, u32> } // Key rebinding system.
KeyBindings::new() -> Self // Creates a new `KeyBindings` instance populated with all defaults.
KeyBindings::is_bindable(action: &str) -> bool // Returns true if `action` is one of the 31 bindable gameplay actions.
KeyBindings::label_of(action: &str) -> &'static str // User-friendly display label for an action (e.g. "Interact / use").
KeyBindings::default_of(action: &str) -> u32 // Default Godot integer key code for an action (0 if unknown).
KeyBindings::code_of(&self, action: &str) -> u32 // Active Godot key code for an action (falls back to default if not present).
KeyBindings::key_of(&self, action: &str) -> Option<(KeyCode, bool)> // Active winit `KeyCode` and shift flag for an action.
KeyBindings::keycode_of(&self, action: &str) -> Option<KeyCode> // Active winit `KeyCode` for an action (ignoring shift modifier).
KeyBindings::conflict_with(&self, action: &str, code: u32) -> Option<&'static str> // Finds another action that already uses the given key code, or None.
KeyBindings::set(&mut self, action: &str, code: u32) // Sets one action's binding code.
KeyBindings::set_key(&mut self, action: &str, key: KeyCode, shift: bool) // Sets one action's binding from a winit `KeyCode`.
KeyBindings::swap(&mut self, a: &str, b: &str) // Swaps the key bindings of two actions.
KeyBindings::reset_all(&mut self) // Resets all bindings back to project defaults.
KeyBindings::overrides(&self) -> HashMap<String, u32> // Returns only the bindings that differ from the defaults (what the settings file keeps).
KeyBindings::apply(&mut self, overrides: &HashMap<String, u32>) // Applies saved overrides on top of defaults.
KeyBindings::key_name(&self, action: &str) -> String // Text representation for an action's current key (e.g. "E", "Shift+G").
KeyBindings::prompt(&self, action: &str, text: &str) -> String // Prompt line with the action's current key, e.g. "[E] Search crate".
KeyBindings::describe(code: u32) -> String // Text representation for an integer key code.
KeyBindings::key_to_godot_code(key: KeyCode, shift: bool) -> Option<u32> // Converts a winit KeyCode and shift flag into a Godot integer key code.
KeyBindings::godot_code_to_key(code: u32) -> Option<(KeyCode, bool)> // Converts a Godot integer key code into a winit KeyCode and shift flag.
KeyBindings::expand(&self, text: &str) -> String // Replaces each `{action}` token in a string with the action's current key name.
KeyBindings::to_settings(&self) -> serde_json::Value // Serializes active key overrides to JSON for settings storage.
KeyBindings::from_settings(&mut self, data: &serde_json::Value) // Loads key overrides from settings JSON.
KeyBindings::to_save(&self) -> serde_json::Value // Alias for `to_settings`.
KeyBindings::from_save(&mut self, data: &serde_json::Value) // Alias for `from_settings`.

game/src/lib.rs
pub mod camera_rig
pub mod input
pub mod keybinds
