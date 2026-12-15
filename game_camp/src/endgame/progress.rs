//! Which victory paths the player has reached. Pure: the caller gathers the numbers.

use super::config::EndgameConfig;

/// The numbers the endings look at, gathered by the game each frame or day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndgameProgress {
    /// The choice made on the final radio (main quest), if any.
    pub story_choice: Option<String>,
    /// Towns taken back.
    pub towns_reclaimed: u32,
    /// The camp's current tier and its highest tier.
    pub camp_tier: u8,
    pub camp_max_tier: u8,
    /// Plague nests destroyed out of all nests in the world.
    pub nests_destroyed: u32,
    pub nests_total: u32,
    /// Boss zombies killed.
    pub bosses_killed: u32,
    /// The player touched the heart under the hills (mystery story).
    pub reached_heart: bool,
}

/// True when the ending `id` is met. Unknown ids are never met.
pub fn ending_met(id: &str, cfg: &EndgameConfig, p: &EndgameProgress) -> bool {
    match id {
        "rescue" => p.story_choice.as_deref() == Some(cfg.rescue_choice.as_str()),
        "rebuild" => {
            p.towns_reclaimed >= cfg.rebuild_towns
                && p.camp_max_tier > 0
                && p.camp_tier >= p.camp_max_tier
        }
        "purge" => {
            p.nests_total > 0
                && p.nests_destroyed >= p.nests_total
                && p.bosses_killed >= cfg.purge_bosses
        }
        "hollow" => p.reached_heart,
        _ => false,
    }
}

/// Ids of every ending met right now, in config order.
pub fn reached_endings(cfg: &EndgameConfig, p: &EndgameProgress) -> Vec<String> {
    cfg.endings
        .iter()
        .filter(|e| ending_met(&e.id, cfg, p))
        .map(|e| e.id.clone())
        .collect()
}
