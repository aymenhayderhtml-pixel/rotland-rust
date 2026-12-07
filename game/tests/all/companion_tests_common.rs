//! Unit and integration tests for companion AI, orders, roles, recovery, and config loading.

pub use glam::Vec3;

pub use game::guild::companion::{
    CompanionAnim, CompanionConfig, CompanionDraw, CompanionEvent, CompanionSquad, CompanionTarget,
    CompanionWorld,
};

pub use game::guild::{GuildRecruit, RecruitOrder, RecruitRole, RecruitState};

pub fn load_cfg() -> CompanionConfig {
    CompanionConfig::from_repo().expect("data/companions.json should load")
}

pub fn make_recruit(id: &str, name: &str, role: RecruitRole, order: RecruitOrder) -> GuildRecruit {
    let mut r = GuildRecruit::new(id, name, role, 1, 15, 100, 30); // new: DECISIONS 2026-11-23
    r.set_order(order);
    r
}

pub fn free_move(from: Vec3, step: Vec3) -> Vec3 {
    from + step
}

pub fn draw_for(squad: &CompanionSquad, id: &str) -> CompanionDraw {
    squad
        .draws()
        .find(|d| d.id == id)
        .expect("companion should exist")
}
