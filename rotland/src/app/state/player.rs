//! Player state: the pose hook, key map, and the actors group.

use game::{CameraRig, GuardPost, GuardTarget, Player, VoiceZombie};
use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;

use crate::{camp_npcs, car_solid, combat, dog_view, fp_weapon, player_visual, wildlife, zombies};

/// Visual hook for the player body (to be rendered by another worker).
#[derive(Clone, Copy, Debug)]
pub struct PlayerPose {
    pub position: Vec3,
    pub yaw: f32,
    pub horizontal_speed: f32,
    pub velocity: Vec3,
    pub on_floor: bool,
    pub crouching: bool,
    pub sprinting: bool,
    pub stamina_frac: f32,
    pub water_depth: f32,
    pub swimming: bool,
    pub climbing: bool,
    pub on_rungs: bool,
    pub first_person: bool,
}

/// The keys of the rebindable actions this frame (Godot KeyBindings; Settings > Controls).
#[derive(Clone)]
pub struct KeyMap {
    pub movement: game::InputBindings,
    pub interact: KeyCode,
    pub reload: KeyCode,
    /// X: cycle ammo type when the weapon has more than one.
    pub cycle_ammo: KeyCode,
    /// G: stay / follow. Works with or without Shift.
    pub dog_stay: KeyCode,
    pub dog_home: (KeyCode, bool),
    /// V10 N4: hold to open the order wheel (Z).
    pub order_wheel: KeyCode,
    pub inventory: KeyCode,
    pub skills: KeyCode,
    pub bounties: KeyCode,
    pub profile: KeyCode,
    pub map: KeyCode,
    pub slots: [KeyCode; 6],
}

impl KeyMap {
    pub fn from_bindings(kb: &game::KeyBindings) -> Self {
        let k = |action: &str, fallback: KeyCode| kb.keycode_of(action).unwrap_or(fallback);
        Self {
            movement: game::InputBindings::from_keybindings(kb),
            interact: k("interact", KeyCode::KeyE),
            reload: k("reload", KeyCode::KeyR),
            cycle_ammo: k("cycle_ammo", KeyCode::KeyX),
            dog_stay: kb.keycode_of("dog_stay").unwrap_or(KeyCode::KeyG),
            dog_home: kb.key_of("dog_home").unwrap_or((KeyCode::KeyK, false)),
            order_wheel: k("order_wheel", KeyCode::KeyZ),
            inventory: k("inventory", KeyCode::Tab),
            skills: k("toggle_skills", KeyCode::KeyL),
            bounties: k("toggle_bounties", KeyCode::KeyJ),
            profile: k("toggle_profile", KeyCode::KeyP),
            map: k("toggle_map", KeyCode::KeyM),
            slots: [
                k("slot_1", KeyCode::Digit1),
                k("slot_2", KeyCode::Digit2),
                k("slot_3", KeyCode::Digit3),
                k("slot_4", KeyCode::Digit4),
                k("slot_5", KeyCode::Digit5),
                k("slot_6", KeyCode::Digit6),
            ],
        }
    }
}

impl Default for KeyMap {
    fn default() -> Self {
        Self::from_bindings(&game::KeyBindings::default())
    }
}

/// The pack model name of a weapon ("res://assets/models/weapons/bat.glb" -> "bat").
pub fn weapon_model_name(def: &game::WeaponDef) -> Option<String> {
    let file = def.model.rsplit('/').next()?;
    Some(file.trim_end_matches(".glb").to_string()).filter(|s| !s.is_empty())
}

/// Player, combat, zombies, wildlife, companion dogs, and vehicles.
#[derive(Default)]
pub struct ActorsState {
    pub player: Vec3,
    pub player_ctrl: Option<Player>,
    pub player_visual: Option<player_visual::PlayerVisual>,
    pub backpack_view: Option<crate::backpack_view::BackpackView>,
    pub camera_rig: Option<CameraRig>,
    pub mover: physics::CharacterMover,
    pub combat: Option<combat::Combat>,
    pub zombies: Option<zombies::Zombies>,
    /// Active bloater toxic clouds (R32-07).
    pub toxic_clouds: game::zombie::ToxicClouds,
    pub wildlife: Option<wildlife::Wildlife>,
    pub dogs: Option<dog_view::DogView>,
    pub horses: Option<crate::horse_view::HorseView>,
    /// Teammates' person models on screen (R23-N5).
    pub team_models: Option<crate::companion_model::CompanionModels>,
    /// V10 N2: raider person models on screen.
    pub raider_models: Option<crate::raiders::RaiderModels>,
    pub cars: Option<game::Cars>,
    /// Motorbikes (V1).
    pub bikes: Option<game::Bikes>,
    /// What the player rides (R49-02). Mirrors `cars.driven_car_id` for cars.
    pub riding: game::Riding,
    /// The rowing boats on the lake (R49-06a). None when the world has no lake.
    pub boats: Option<crate::boat_world::BoatWorld>,
    /// V6: cargo rafts, skiffs and docks (saved under "rafts").
    pub rafts: crate::rafts::RaftWorld,
    /// V10 W5 V4: the hand cart and the car trailer (saved under "carts").
    pub carts: Option<crate::carts::CartPlay>,
    /// R101: the passenger train running the outer rail loop.
    pub train: Option<crate::train_play::TrainWorld>,
    /// V5: the rail handcar on the train loop (saved under "handcar").
    pub handcar: Option<crate::handcar::HandcarWorld>,
    pub car_input: game::CarInput,
    pub car_camera: game::CarCamera,
    pub car_solids: car_solid::ParkedCarSolids,
    pub fp_sway: fp_weapon::FpSway,
    pub fp_motion: game::FpMotion,
    pub vault: game::VaultState,
    pub mantle: game::MantleState,
    pub slide: game::SlideState,
    pub hit_react: game::HitReactState,
    pub guard: game::GuardState,
    /// V10 C7-WIRE: the shield in the off hand (item id + wear), None when no shield is held.
    pub shield: Option<crate::shields::HeldShield>,
    pub shove_scratch: Vec<(u64, Vec3)>,
    pub open_trunk: Option<String>,
    /// Mini-map noise rings from guns, the car and screams (R61-10).
    pub noise_rings: crate::app::minimap_noise::MinimapRings,
    pub camp_guards: Option<game::CampGuards>,
    pub camp_npcs: Option<camp_npcs::CampNpcs>,
    pub rescue_view: Option<crate::rescue_view::RescueView>,
    /// Camp gunsmith bench and outer-town gun shopkeepers (R37-08).
    pub gunsmith_world: crate::gunsmith_play::GunsmithWorld,
    pub zombie_voices: Option<game::ZombieVoices>,
    pub climb: game::LadderClimb,
    pub downed: crate::downed_play::DownedPlay,
    pub grenades: crate::grenade_play::GrenadePlay,
    pub was_dead: bool,
    pub bites_scratch: Vec<f32>,
    pub zombie_pos_scratch: Vec<(u64, Vec3)>,
    pub voice_zombies_scratch: Vec<VoiceZombie>,
    pub guard_posts_scratch: Vec<GuardPost>,
    pub guard_targets_scratch: Vec<GuardTarget>,
    pub zombie_status_scratch: Vec<(u64, Vec3, bool)>,
    pub noises_scratch: Vec<(Vec3, f32)>,
    /// What the zombies hear this frame: the player's noises plus last frame's screams (reused buffer).
    pub heard_scratch: Vec<game::zombie::Noise>,
    /// Screams from last frame, heard by the other zombies this frame (ZombieAI.Actions SpotPlayer).
    pub scream_noises: Vec<game::zombie::Noise>,
    pub animal_status_scratch: Vec<(u64, Vec3, bool)>,
    pub car_solids_scratch: Vec<(String, Mat4, bool)>,
    pub car_targets_scratch: Vec<(u64, Vec3)>,
    pub car_gone_scratch: Vec<glam::IVec2>,
    /// Melee hit pause, camera shake and their numbers (R55).
    pub hit_pause: game::HitPause,
    pub melee_shake: game::MeleeShake,
    pub hit_feel_cfg: game::HitFeelConfig,
}

impl ActorsState {
    /// Pose hook exposing player state for visual character models and animations.
    pub fn player_pose(&self) -> Option<PlayerPose> {
        let p = self.player_ctrl.as_ref()?;
        let rig = self.camera_rig.as_ref()?;
        Some(PlayerPose {
            position: p.position,
            yaw: p.yaw,
            horizontal_speed: p.horizontal_speed(),
            velocity: p.velocity,
            on_floor: p.on_floor,
            crouching: p.crouching,
            sprinting: p.is_sprinting,
            stamina_frac: if p.stamina.max > 0.0 {
                (p.stamina.current / p.stamina.max).clamp(0.0, 1.0)
            } else {
                1.0
            },
            water_depth: p.water_depth,
            swimming: p.in_deep_water,
            climbing: self.climb.is_active(),
            on_rungs: self.climb.is_on_rungs(),
            first_person: rig.is_first_person,
        })
    }
}
