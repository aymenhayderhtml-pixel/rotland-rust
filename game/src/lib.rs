//! # game
//!
//! Facade crate re-exporting `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`,
//! plus `camera_rig`, `input`, and `keybinds`.

pub mod camera_rig;
pub mod input;
pub mod keybinds;

pub use game_core::{
    armor, damage, dev_panel, difficulty, dir, health, hints, hud_math, items, journal, loot, nav,
    profile_stats, skills, weapons,
};
pub use game_zombie::{
    director, flowfield, horde, metro_spawn, night_chase, poi_zombies, spawner, spawner_config, stadium_horde, street_herds,
    zombie, zombie_voices,
};
pub use game_zombie::chasing; // new: R44 safe house travel check
pub use game_zombie::bosses; // new: V10 Z4 boss zombies
pub use game_zombie::adapt; // new: v3 W4 the Rot adapts
pub use game_zombie::influence; // new: R79 influence maps (scent, noise, kill zones, camp sectors)
pub use game_zombie::far_lod; // new: R81 far kinematic zombie LOD
pub use game_zombie::horde_tactics; // new: R83 horde tactics (S15) and pile-up climbing
pub use game_zombie::wandering_herds; // new: R80 wandering mega-herds (S4)
pub use game_zombie::horse_target; // new: R53-06 (shared line)
pub use game_camp::{
    blood_moon, bounties, building, camp, camp_guards, camp_jobs, camp_nights, camp_upgrades, campfire, claims, comfort, crafting, economy, factions,
    farming, guild, gunsmith, map, morale, mystery, power, rescue, rescue_floor, rescue_place, team_anim, workstations,
    world_aging, world_events,
};
pub use game_player::{
    clothing, death_anim, downed, fatigue, fishing, fp_motion, gun_feel, guns, heavy_carry, hygiene, hit_feel, hit_react, ladders, medical, melee_combo,
    night_vision, nutrition, player, professions, riding_weapon, survival, swim_hands, swimming, handcar, train, trees, vault, vehicles, weight,
};
pub use game_world::{animal_fights, animals, crows, dogs, gadgets, grenade, guns_fire, horse_herds, horses, melee, melee_depth, melee_guard, orders, pens, livestock, projectiles, radio, raiders, region, road_events, safe_house};

pub use game_core::armor::*;
pub use game_core::springs; // new: R85 springs (S9)
pub use game_core::ragdoll; // new: R86 ragdolls (S10)
pub use game_core::marks; // new: R85 bullet holes
pub use game_core::{fire, footprints, wetness, wind_carry}; // new: R88, R89 fire
pub use game_core::gore; // new: R87 wounds and limb loss
pub use game_core::particles; // new: R85 particles
pub use game_core::damage::DamageInfo;
pub use game_core::dev_panel::*;
pub use game_core::difficulty::*;
pub use game_core::dir::*;
pub use game_core::health::{DamageResult, Health, HealthEvent, IgnoredReason};
pub use game_core::hints::*;
pub use game_core::items::*;
pub use game_core::loot::*;
pub use game_core::profile_stats::*;
pub use game_core::skills::*;
pub use game_core::weapons::{
    GUN_PARTS_REPAIR_AMOUNT, apply_hit_wear, apply_shot_wear, bleed_chance, can_fit, effective_stats,
    has_weapon_light, is_broken, jam_chance, jam_roll, kick_mult, melee_damage_bonus,
    melee_damage_mult, repair_with_parts, spread_mult, swing_speed_mult,
    AttachEffects, AttachSlot, AttachmentDef,
    AttachmentLoadError, AttachmentRegistry, WeaponAnim, WeaponDef, WeaponHold, WeaponKind,
    AmmoDef, AmmoEffect, AmmoLoadError, AmmoRegistry, armor_mult_for_tag,
    WeaponLoadError, WeaponRegistry, WeaponScope, WeaponWearEntry, WearConfig, WearLoadError,
};

pub use game_zombie::director::*;
pub use game_zombie::flowfield::FlowField;
pub use game_zombie::horde::*;
pub use game_zombie::metro_spawn::*;
pub use game_zombie::mine_spawn::*; // new: MINE-7 mine zombie spawn points
pub use game_zombie::nests; // new: V10 W4 Z3 plague nests
pub use game_camp::towers; // new: V10 W5 W7 radio towers
pub use game_camp::reclaim; // new: V10 N6 town reclaim
pub use game_camp::furniture; // new: V10 W6 B7 furniture pieces
pub use game_camp::traps; // new: V10 W5 B3 placeable traps
pub use game_camp::endgame; // new: V10 P3 victory paths
pub use game_camp::main_quest; // new: V10 N5 the main story
pub use game_zombie::poi_zombies::*;
pub use game_zombie::spawner::{
    ActiveZombie, CampDensityRule, SpawnConfig, SpawnConfigData, SpawnContext, SpawnOrder,
    SpawnOrders, SpawnTypeEntry, SpawnTypeTable, Spawner, SpawnerRng,
};
pub use game_zombie::street_herds::*;
pub use game_zombie::zombie_voices::*;

pub use game_camp::bounties::*;
pub use game_camp::building::*;
pub use game_camp::camp::*;
pub use game_camp::camp_guards::*;
pub use game_camp::camp_upgrades::*;
pub use game_camp::campfire::*;
pub use game_camp::comfort::*;
pub use game_camp::crafting::*;
pub use game_camp::economy::*;
pub use game_camp::factions::*;
pub use game_camp::farming::*;
pub use game_camp::guild::*;
pub use game_camp::jobs;
pub use game_camp::distress;
pub use game_camp::gunsmith::{
    buy_check, fit, fit_at_shop, fit_cost, fit_slot, fit_slot_at_shop, remove_mod, remove_mod_slot,
    repair, repair_all, repair_all_cost, repair_cost, repair_slot, sell_slot, sell_value,
    BuyResult, CampStockEntry, GunsmithConfig, GunsmithConfigData, GunsmithError,
    GunsmithLoadError, GunsmithPriceEntry, GunsmithStock, SellResult, ShopKind, ShopStock,
    TownShopConfig, GUNSMITH_SAVE_ID,
};
pub use game_camp::map::*;
pub use game_camp::team_anim::{
    plan_npc_anim, NpcAnimInput, NpcAnimPlan, NpcAnimRole, NpcAnimTrack, RoleAnimConfig,
    TeamAnimConfig, TeamLodConfig, TeamRolesConfig,
};

pub use game_player::death_anim::{
    DeathAnimConfig, DeathCause, DeathChoice, DeathClipSpec, ZombieDeathClips,
};
pub use game_player::downed::{BANDAGE_ITEM, Downed, DownedConfig, DownedEvent, DownedPhase, ReviveBy};
pub use game_player::fishing::{
    can_fish_at, FishingConfig, FishingEvent, FishingInput, FishingMachine, FishingPhase,
    FishingSession,
};
pub use game_player::fp_motion::{FpMotion, FpMotionConfig, FpMotionInput};
pub use game_player::gun_feel::{
    GunFeelConfig, GunFeelDef, GunFeelDefaults, GunFeelLoadError, GunFeelState,
};
pub use game_player::hit_feel::{BloodMark, BloodPool, HitFeelConfig, HitPause, MeleeShake};
pub use game_player::hit_react::{HitInput, HitReactConfig, HitReactState, HitReaction, HitSide, hit_side};
pub use game_player::ladders::*;
pub use game_player::mining::{ore_key, MineHit, MiningConfig, OreNode, OreNodes, MINE_ORE_KEY, MINE_ORE_SAVE_ID}; // new: MINE-5 pickaxe ore rocks
pub use game_player::melee_combo::{ComboMove, MeleeComboState, MeleeMovesConfig};
pub use game_player::night_vision::{NightVision, BATTERY_ITEM};
pub use game_player::player::*;
pub use game_player::Riding;
pub use game_player::boats;
pub use game_player::carts;
pub use game_player::riding_water;
pub use game_player::storage;
pub use game_player::survival::*;
pub use game_player::medical::*; // new: V10 S1 medical conditions
pub use game_player::stealth; // new: V10 C1 player visibility rules
pub use game_player::swim_hands::{SwimHands, SwimHandsChange};
pub use game_player::swimming::{
    evaluate_water, is_on_dock, river_zone_at, speed_multiplier_for_zone, try_gather_dirty_water,
    SwimmingConfig, WaterMovementResult,
};
pub use game_player::trees::*;
pub use game_player::vault::{VaultConfig, VaultKind, VaultPlan, VaultState, find_vault};
pub use game_player::mantle::{
    MANTLE_CLIP, MantleConfig, MantlePlan, MantleState, SlideConfig, SlideState, find_mantle,
}; // new: V10 C6 mantle + slide
pub use game_player::vehicles::*;

pub use game_world::animals::*;
pub use game_world::crows::*;
pub use game_world::dogs::*;
pub use game_world::grenade::*;
pub use game_world::horses::*;
pub use game_world::melee_guard::{GuardConfig, GuardEvent, GuardInput, GuardState, shove_targets};
pub use game_world::projectiles::*;
pub use game_world::radio::*;

pub use camera_rig::*;
pub use input::{actions_from_input, Actions, InputBindings};
pub use keybinds::*;
