//! Night stalker spawn rules for the live zombies (R61-11): the cap and the night-only rule, and
//! loading `data/stalker.json` once.

use game::zombie::{StalkerConfig, is_stalker, may_spawn};

use super::Zombies;

/// The zombie type id of the night stalker (same name as `game::zombie::STALKER_ID`).
const STALKER: &str = "stalker";

/// Reads `data/stalker.json` (once, at start). None when it cannot be read: then no stalker may spawn.
pub(super) fn load_stalker_cfg() -> Option<StalkerConfig> {
    let path = paths::repo_path("data/stalker.json");
    let loaded = std::fs::read_to_string(&path)
        .map_err(|err| err.to_string())
        .and_then(|text| StalkerConfig::from_json(&text));
    match loaded {
        Ok(cfg) => Some(cfg),
        Err(err) => {
            log::error!("data/stalker.json not loaded, no night stalkers will spawn: {err}");
            None
        }
    }
}

impl Zombies {
    /// How many live stalkers there are now (dead ones on their corpse timer do not count).
    pub fn count_kind(&self, kind: &str) -> usize {
        self.list
            .iter()
            .filter(|z| z.kind == kind && !z.health.is_dead())
            .count()
    }

    /// True when a zombie of `kind` may appear now. A stalker needs night and room under its cap;
    /// every other kind is always allowed.
    pub fn kind_allowed(&self, kind: &str, is_night: bool) -> bool {
        if !is_stalker(kind) {
            return true;
        }
        self.stalker_cfg.as_ref().is_some_and(|cfg| {
            may_spawn(self.count_kind(STALKER), cfg.max_alive, is_night)
        })
    }
}

#[cfg(test)]
mod tests {
    use game::zombie::{StalkerConfig, ZombieDefs};
    use glam::Vec3;

    use super::super::Zombies;

    fn stalker_cfg() -> StalkerConfig {
        let text = std::fs::read_to_string(paths::repo_path("data/stalker.json")).unwrap();
        StalkerConfig::from_json(&text).expect("data/stalker.json loads")
    }

    fn zombies_with_stalkers() -> Zombies {
        let defs = ZombieDefs::load_default().expect("data/zombies.json loads");
        let mut z = Zombies::new_for_test(defs, 0.1);
        z.stalker_cfg = Some(stalker_cfg());
        z
    }

    #[test]
    fn stalker_wiring_count_kind_counts_live_stalkers() {
        let mut z = zombies_with_stalkers();
        assert_eq!(z.count_kind("stalker"), 0);
        z.spawn_kind("stalker", Vec3::ZERO).expect("stalker type exists");
        z.spawn_kind("walker", Vec3::ZERO).expect("walker type exists");
        assert_eq!(z.count_kind("stalker"), 1, "walkers are not counted");
        assert_eq!(z.count_kind("walker"), 1);
        z.list[0].health.kill();
        assert_eq!(z.count_kind("stalker"), 0, "a dead stalker does not count");
    }

    #[test]
    fn stalker_wiring_kind_allowed_by_night_and_cap() {
        let mut z = zombies_with_stalkers();
        assert!(z.kind_allowed("walker", false), "other kinds are always allowed");
        assert!(!z.kind_allowed("stalker", false), "no stalker by day");
        assert!(z.kind_allowed("stalker", true), "one stalker allowed at night");
        z.spawn_kind("stalker", Vec3::ZERO).expect("stalker type exists");
        assert!(!z.kind_allowed("stalker", true), "the cap is reached");
    }

    #[test]
    fn stalker_wiring_no_stalker_without_config() {
        let defs = ZombieDefs::load_default().expect("data/zombies.json loads");
        let z = Zombies::new_for_test(defs, 0.1);
        assert!(!z.kind_allowed("stalker", true), "no data, no stalker");
    }

    #[test]
    fn stalker_wiring_stalker_id_is_recognised() {
        assert_eq!(super::STALKER, game::zombie::stalker::STALKER_ID);
    }

    #[test]
    fn stalker_wiring_load_reads_the_repo_file() {
        assert!(super::load_stalker_cfg().is_some());
    }
}
