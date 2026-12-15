//! Player HUD: health, stamina, crosshair, hotbar with icons, compass, clock, FPS, ammo,
//! pet dog status, safe zone label, dynamic key help bar, rifle scope overlay,
//! damage direction indicators, pickup popups, event notifications, and polished vital bars.
//!
//! Layout, sizes, and colours ported from Godot C# HUD:
//! - `scripts/UI/HUD.cs`
//! - `scripts/UI/Compass.cs`, `scripts/UI/CompassMath.cs`
//! - `scripts/UI/Crosshair.cs`
//! - `scripts/UI/ScopeOverlay.cs`
//! - `scripts/UI/HotbarBar.cs`, `scripts/UI/ItemIcons.cs`
//! - `scripts/Dogs/DogHud.cs`
//! - `scripts/UI/SafeZoneLabel.cs`
//! - `scripts/UI/KeyBar.cs`
//! - GitHub issues #2, #4, #18 (UI-001, UI-002)

pub mod ammo;
pub mod boat_motor;
pub mod boosts;
pub mod boss_bar;
pub mod chase_meter;
pub mod clock;
pub mod comfort;
pub mod compass;
pub mod config;
pub mod crosshair;
pub mod damage;
pub mod death;
pub mod downed;
mod draw;
pub mod events;
pub mod fps;
pub mod horse;
pub mod hint;
pub mod hotbar;
pub mod key_bar;
pub mod layout;
mod manager;
pub mod medical;
pub mod notification;
pub mod pickup;
pub mod region_banner;
pub mod safe_zone;
pub mod scope;
pub mod stealth;
mod state;
pub mod text;
pub mod train;
pub mod vehicle;
pub mod vitals;
pub mod fatigue; // new: V10 W8 S7 fatigue bar
pub mod warmth;
pub mod weight;
pub mod world_event;

#[path = "../icons.rs"]
pub mod icons;

pub use boat_motor::{motor_notices, MotorHudInfo, MotorKeyNames, MotorNoticeFlags};
pub use boosts::{BoostsHudInfo, MealHud, MEAL_PILLS};
pub use chase_meter::ChaseMeterInfo;
pub use comfort::ComfortHudInfo;
pub use compass::{CampHudInfo, CompassPinHudInfo, WaypointHudInfo};
pub use config::HudConfig;
pub use damage::DamageIndicator;
pub use downed::DownedHudInfo;
pub use draw::draw_hud;
pub use events::{
    direction_word_from_angle, direction_word_to_target, EventCooldowns, EventKind, HordeIndicator,
};
pub use game::hud_math::HeldKind;
pub use icons::IconCache;
pub use manager::Hud;
pub use medical::{ConditionChip, MedicalHudInfo};
pub use notification::{HudNotification, HudNotifications, NotificationKind};
pub use pickup::PickupPopup;
pub use stealth::StealthHudInfo;
pub use state::{HotbarSlot, HudState, KeyLabels};
pub use vehicle::VehicleHudInfo;
pub use vitals::{DogHudInfo, VitalsTrailState};
pub use warmth::{WarmthHudInfo, WarmthHudState};
pub use weight::WeightHudInfo;
