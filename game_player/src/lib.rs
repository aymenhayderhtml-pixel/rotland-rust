pub mod death_anim;
pub mod downed;
pub mod fishing;
pub mod fatigue; // new: V10 W8 S7 fatigue bar
pub mod fp_motion;
pub mod gun_feel;
pub mod gun_spring;
pub mod guns;
pub mod heavy_carry;
pub mod hygiene;
pub mod hit_feel;
pub mod hit_react;
pub mod boats;
pub mod rafts;
pub mod carts;
pub mod clothing;
pub mod ladders;
pub mod mantle;
pub mod medical;
pub mod melee_combo;
pub mod mining;
pub mod night_vision;
pub mod nutrition;
pub mod player;
pub mod professions;
pub mod riding;
pub mod riding_weapon;
pub mod riding_water;
pub mod stealth;
pub mod storage;
pub mod survival;
pub mod swim_hands;
pub mod swimming;
pub mod trees;
pub mod handcar;
pub mod horse_gear;
pub mod train;
pub mod vault;
pub mod vehicles;
pub mod weight;

pub use death_anim::{DeathAnimConfig, DeathCause, DeathChoice, DeathClipSpec, ZombieDeathClips};
pub use downed::{BANDAGE_ITEM, Downed, DownedConfig, DownedEvent, DownedPhase, ReviveBy};
pub use fishing::{
    can_fish_at, FishingConfig, FishingEvent, FishingInput, FishingMachine, FishingPhase,
    FishingSession,
};
pub use fp_motion::{FpMotion, FpMotionConfig, FpMotionInput};
pub use gun_feel::{GunFeelConfig, GunFeelDef, GunFeelDefaults, GunFeelLoadError, GunFeelState};
pub use guns::*;
pub use hit_feel::{BloodMark, BloodPool, HitFeelConfig, HitPause, MeleeShake};
pub use hit_react::{HitInput, HitReactConfig, HitReactState, HitReaction, HitSide, hit_side};
pub use ladders::*;
pub use mantle::{
    MANTLE_CLIP, MantleConfig, MantlePlan, MantleState, SlideConfig, SlideState, find_mantle,
};
pub use medical::{
    ActiveCondition, ConditionKind, CureDef, CureOutcome, FoodPoisoningConfig, MedicalConfig,
    MedicalEvent, MedicalState, MedicalTick,
};
pub use melee_combo::{ComboMove, MeleeComboState, MeleeMovesConfig};
pub use night_vision::{NightVision, BATTERY_ITEM};
pub use player::*;
pub use riding::Riding;
pub use stealth::*;
pub use survival::*;
pub use swim_hands::{SwimHands, SwimHandsChange};
pub use swimming::{
    evaluate_water, is_on_dock, river_zone_at, speed_multiplier_for_zone, try_gather_dirty_water,
    SwimmingConfig, WaterMovementResult,
};
pub use trees::*;
pub use vault::{VaultConfig, VaultKind, VaultPlan, VaultState, find_vault};
pub use vehicles::*;
