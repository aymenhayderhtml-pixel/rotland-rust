use std::sync::RwLock;

use world::CampLevels;

static CLI_OVERRIDE: RwLock<Option<CampLevels>> = RwLock::new(None);

/// Parses `--camp-levels=W,G,K,T` (or `W,G,K,T,S`) into `CampLevels`.
/// `max` (any case) gives every line at its max level from `data/camp_upgrades.json`.
pub fn parse_camp_levels(s: &str) -> Option<CampLevels> {
    if s.trim().eq_ignore_ascii_case("max") {
        return max_camp_levels();
    }
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 4 && parts.len() != 5 {
        return None;
    }
    let walls = parts[0].trim().parse::<u8>().ok()?;
    let guards = parts[1].trim().parse::<u8>().ok()?;
    let workshop = parts[2].trim().parse::<u8>().ok()?;
    let traders = parts[3].trim().parse::<u8>().ok()?;
    let gunsmith = match parts.get(4) {
        Some(p) => p.trim().parse::<u8>().ok()?,
        None => 0,
    };
    Some(CampLevels {
        walls,
        guards,
        workshop,
        traders,
        gunsmith,
    })
}

/// Every camp line at its max level, read from `data/camp_upgrades.json`.
fn max_camp_levels() -> Option<CampLevels> {
    use game::camp_upgrades::{CampUpgradesConfig, UpgradeLine};
    let cfg = CampUpgradesConfig::load_default().ok()?;
    Some(CampLevels {
        walls: cfg.max_level(UpgradeLine::Walls),
        guards: cfg.max_level(UpgradeLine::Guards),
        workshop: cfg.max_level(UpgradeLine::Workshop),
        traders: cfg.max_level(UpgradeLine::Traders),
        gunsmith: cfg.max_level(UpgradeLine::Gunsmith),
    })
}

/// Sets the CLI override levels in-memory.
#[cfg(test)]
pub fn set_override_levels(levels: Option<CampLevels>) {
    if let Ok(mut lock) = CLI_OVERRIDE.write() {
        *lock = levels;
    }
}

/// Returns the active override levels: the in-memory override, else the scene's `camp_levels`.
pub fn override_levels() -> Option<CampLevels> {
    if let Ok(lock) = CLI_OVERRIDE.read()
        && lock.is_some()
    {
        return *lock;
    }
    crate::scene::active().camp_levels.as_deref().and_then(parse_camp_levels)
}
