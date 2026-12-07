//! Integration tests for camp life and settlement NPCs (tasks/R5-04-camp-life.md).

pub use glam::Vec3;

pub use serde_json::json;

pub use world::{SettlementConfig, SettlementConfigData, SettlementSite};

pub use game::camp::{
    CampJob, CampLifeConfig, CampLifeDirector, CampState, ResidentOutput, SettlementGuard,
    SettlementNpc, SettlementWatcher,
};

pub fn default_test_site() -> SettlementSite {
    SettlementSite::new("camp_1", Vec3::ZERO, 0.0)
}

pub fn test_settlement_config() -> SettlementConfigData {
    let mut npc_models = std::collections::HashMap::new();
    npc_models.insert("npc_trader".to_string(), "npc_trader".to_string());
    npc_models.insert("npc_banker".to_string(), "npc_trader".to_string());
    npc_models.insert("npc_guard".to_string(), "npc_guard".to_string());
    npc_models.insert("npc_survivor".to_string(), "npc_survivor".to_string());

    SettlementConfigData {
        search_radius_chunks: 6,
        lot_size: 40.0,
        flat_radius: 24.0,
        blend_radius: 36.0,
        relief_limit: 8.0,
        cliff_check_radius: 40.0,
        max_slope_deg: 35.0,
        clear_radius: 32.0,
        safe_zone_half: 17.5,
        safe_zone_padding: 40.0,
        respawn_offset: [0.0, -2.6],
        guard_range: 40.0,
        guard_sight_interval: 0.5,
        guard_fire_interval: 1.2,
        guard_damage: 60.0,
        guard_miss_chance: 0.15,
        guard_eye_height: 1.6,
        npc_models,
    }
}
