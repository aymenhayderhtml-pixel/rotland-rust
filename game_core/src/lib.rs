pub mod actions;
pub mod armor;
pub mod damage;
pub mod dev_panel;
pub mod difficulty;
pub mod dir;
pub mod fire; // new: R89 fire spread
pub mod footprints; // new: R88 footprints in snow and mud
pub mod gore;
pub mod health;
pub mod hints;
pub mod hud_math;
pub mod items;
pub mod journal; // new: V10 P6 the auto journal
pub mod loot;
pub mod marks;
pub mod nav; // new: R90 navmesh pathfinding
pub mod particles;
pub mod profile_stats;
pub mod ragdoll;
pub mod skills;
pub mod wetness; // new: R88 wet world
pub mod wind_carry; // new: R88 wind carries smell and sound
pub mod springs;
pub mod weapons;

pub use actions::Actions;
pub use armor::*;
pub use damage::DamageInfo;
pub use dev_panel::*;
pub use difficulty::*;
pub use dir::*;
pub use health::{DamageResult, Health, HealthEvent, IgnoredReason};
pub use hints::*;
pub use items::*;
pub use loot::*;
pub use profile_stats::*;
pub use skills::*;
pub use weapons::{
    GUN_PARTS_REPAIR_AMOUNT, apply_hit_wear, apply_shot_wear, bleed_chance, can_fit, effective_stats,
    has_weapon_light, is_broken, jam_chance, jam_roll, kick_mult, melee_damage_bonus,
    melee_damage_mult, repair_with_parts, spread_mult, swing_speed_mult,
    AttachEffects, AttachSlot, AttachmentDef,
    AttachmentLoadError, AttachmentRegistry, WeaponAnim, WeaponDef, WeaponHold, WeaponKind,
    WeaponLoadError, WeaponRegistry, WeaponScope, WeaponWearEntry, WearConfig, WearLoadError,
};
