//! Camp upgrade visual models and colliders (walls, gates, towers, workshop, doctor, mechanic).
//!
//! Holds the active prop instances and physics colliders for the camp's upgrade levels.
//! When levels change (upgrade finishes or save loads), rebuilds props via `world::camp_upgrade_props`
//! and updates colliders in `PhysicsWorld`.

use std::sync::RwLock;

#[cfg(test)]
use engine::EngineArgs;
use engine::render::GpuMesh;
use pack::ModelPack;
use physics::{ColliderHandle, PhysicsWorld};
use world::camp_layout::camp_pen_props;
use world::{
    camp_upgrade_props_night, CampLayoutConfigData, CampLevels, CampNightLook, PropInstance,
    SettlementConfig, SettlementConfigData, SettlementSite,
};

use crate::floodlight_glow;

use crate::props::{Placed, PropLibrary};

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

/// Returns the active override levels from CLI args or in-memory override.
pub fn override_levels() -> Option<CampLevels> {
    if let Ok(lock) = CLI_OVERRIDE.read()
        && lock.is_some()
    {
        return *lock;
    }
    for arg in std::env::args() {
        if let Some(val) = arg.strip_prefix("--camp-levels=")
            && let Some(levels) = parse_camp_levels(val)
        {
            return Some(levels);
        }
    }
    None
}

/// Initializes CLI override from engine args if provided.
#[cfg(test)]
pub fn init(args: &EngineArgs) {
    if let Some(val) = args.value("--camp-levels") {
        set_override_levels(parse_camp_levels(val));
    }
}

/// Holds the current prop list and placed instances for the camp upgrade levels.
#[derive(Default)]
pub struct CampUpgradeView {
    current_levels: Option<CampLevels>,
    current_look: Option<CampNightLook>,
    props: Vec<PropInstance>,
    placed: Vec<Placed>,
    colliders: Vec<ColliderHandle>,
    /// Camp layout and settlement data for the guard posts and lamp glow, loaded once (not saved).
    layout: Option<CampLayoutConfigData>,
    settlement: Option<SettlementConfigData>,
    /// The self-lit floodlight lens mesh, built on first update.
    glow: Option<GpuMesh>,
}

impl CampUpgradeView {
    pub fn new() -> Self {
        Self::default()
    }

    /// Layout and settlement data, loaded on first use and reused after that.
    pub fn guard_inputs(&mut self) -> Option<(&CampLayoutConfigData, &SettlementConfigData)> {
        if self.layout.is_none() {
            self.layout = Some(CampLayoutConfigData::load_default());
        }
        if self.settlement.is_none() {
            let path = paths::repo_path("data/settlements.json");
            match SettlementConfig::load_from_file(&path) {
                Ok(cfg) => self.settlement = Some(cfg),
                Err(e) => log::warn!("camp guards: {}: {e}", path.display()),
            }
        }
        Some((self.layout.as_ref()?, self.settlement.as_ref()?))
    }

    /// The cached layout, once `guard_inputs` has loaded it.
    pub fn layout_ref(&self) -> Option<&CampLayoutConfigData> {
        self.layout.as_ref()
    }

    /// The floodlight lens mesh, once an update has built it.
    pub fn floodlight_glow(&self) -> Option<&GpuMesh> {
        self.glow.as_ref()
    }

    pub fn props(&self) -> &[PropInstance] {
        &self.props
    }

    pub fn current_levels(&self) -> Option<CampLevels> {
        self.current_levels
    }

    pub fn placed(&self) -> &[Placed] {
        &self.placed
    }

    pub fn colliders(&self) -> &[ColliderHandle] {
        &self.colliders
    }

    /// Pure prop synchronization: rebuilds prop list only if levels changed.
    /// Returns true if rebuilt, false if unchanged.
    pub fn sync_props(&mut self, site: &SettlementSite, levels: CampLevels) -> bool {
        self.sync_props_night(site, levels, CampNightLook::default())
    }

    /// Pure prop synchronization with camp-night wall look and red smoke.
    /// Returns true if rebuilt, false if neither levels nor look changed.
    pub fn sync_props_night(
        &mut self,
        site: &SettlementSite,
        levels: CampLevels,
        look: CampNightLook,
    ) -> bool {
        if self.current_levels == Some(levels) && self.current_look == Some(look) {
            return false;
        }
        self.current_levels = Some(levels);
        self.current_look = Some(look);
        let cfg = CampLayoutConfigData::load_default();
        // The stable and kennel stand at every level, not only when upgraded (R59-08)
        self.props = camp_upgrade_props_night(site, levels, look, &cfg);
        self.props.extend(camp_pen_props(site, &cfg));
        true
    }

    /// Synchronizes physics colliders using a shape lookup function.
    pub fn sync_colliders(
        &mut self,
        physics: &mut PhysicsWorld,
        shapes_for_model: impl Fn(&str) -> Vec<Vec<[f32; 3]>>,
    ) {
        for handle in self.colliders.drain(..) {
            physics.remove(handle);
        }
        for prop in &self.props {
            let shapes = shapes_for_model(&prop.model);
            if !shapes.is_empty() {
                let handle = physics.add_static(&shapes, prop.position, prop.yaw, prop.scale);
                self.colliders.push(handle);
            }
        }
        physics.update_broad_phase();
    }

    /// Clears any physics colliders currently registered.
    pub fn clear_colliders(&mut self, physics: &mut PhysicsWorld) {
        for handle in self.colliders.drain(..) {
            physics.remove(handle);
        }
        physics.update_broad_phase();
    }

    /// Updates prop list, colliders, and visual placed instances when levels or night look change.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        device: &wgpu::Device,
        pack: &ModelPack,
        library: &mut PropLibrary,
        physics: &mut PhysicsWorld,
        site: &SettlementSite,
        levels: CampLevels,
        look: CampNightLook,
    ) -> bool {
        self.glow.get_or_insert_with(|| floodlight_glow::lens_mesh(device));
        if !self.sync_props_night(site, levels, look) {
            return false;
        }

        self.sync_colliders(physics, |model| {
            pack.find(model)
                .map(|m| m.colliders.iter().map(|c| c.points.clone()).collect())
                .unwrap_or_default()
        });

        self.placed.clear();
        for prop in &self.props {
            // building = true gives LOD and shadow rules like other settlement buildings; smoke is not a building
            if let Some(slot) = library.get(device, pack, &prop.model, !prop.model.starts_with("camp_red_smoke")) {
                self.placed.push(library.place(slot, prop.position, prop.yaw, prop.scale));
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn dummy_site() -> SettlementSite {
        SettlementSite::new("camp_0", Vec3::new(100.0, 5.0, -100.0), 0.0)
    }

    #[test]
    fn test_level_0_has_no_props() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let changed = view.sync_props(&site, CampLevels::default());
        assert!(changed);
        // Level 0 has no upgrade props; only the two pens stand there (R59-08)
        assert!(
            view.props().iter().all(|p| p.model == "camp_stable" || p.model == "camp_kennel"),
            "level 0 must have no upgrade props"
        );
        assert_eq!(view.current_levels(), Some(CampLevels::default()));
    }

    #[test]
    fn test_level_change_produces_new_list() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();

        // Level 0 -> only the two pens (R59-08)
        view.sync_props(&site, CampLevels::default());
        assert_eq!(view.props().len(), 2);

        // Level 1 walls -> generates walls + gate
        let lvl1 = CampLevels {
            walls: 1,
            ..Default::default()
        };
        let changed = view.sync_props(&site, lvl1);
        assert!(changed);
        assert!(!view.props().is_empty());
        let count_lvl1 = view.props().len();
        assert_eq!(view.current_levels(), Some(lvl1));

        // Level 2 with guards and workshop -> different props list
        let lvl2 = CampLevels {
            walls: 2,
            guards: 1,
            workshop: 1,
            traders: 2,
            gunsmith: 0,
        };
        let changed2 = view.sync_props(&site, lvl2);
        assert!(changed2);
        assert_ne!(view.props().len(), count_lvl1);
        assert_eq!(view.current_levels(), Some(lvl2));
    }

    #[test]
    fn test_same_levels_produce_no_rebuild() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();

        let lvl = CampLevels {
            walls: 1,
            guards: 1,
            workshop: 0,
            traders: 0,
            gunsmith: 0,
        };
        let changed1 = view.sync_props(&site, lvl);
        assert!(changed1);
        let ptr1 = view.props().as_ptr();

        let changed2 = view.sync_props(&site, lvl);
        assert!(!changed2);
        let ptr2 = view.props().as_ptr();
        assert_eq!(ptr1, ptr2, "props slice should not be reallocated");
    }

    #[test]
    fn test_sync_colliders_and_clear() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let mut physics = PhysicsWorld::new();

        let cube = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 2.0, -1.0],
            [-1.0, 2.0, -1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
            [-1.0, 2.0, 1.0],
        ];

        let lvl = CampLevels {
            walls: 1,
            ..Default::default()
        };
        view.sync_props(&site, lvl);
        view.sync_colliders(&mut physics, |_| vec![cube.clone()]);
        assert_eq!(view.colliders().len(), view.props().len());

        view.clear_colliders(&mut physics);
        assert_eq!(view.colliders().len(), 0);
    }

    #[test]
    fn camp_pose_levels_max_word() {
        let max = parse_camp_levels("Max").expect("max parses");
        assert_eq!(parse_camp_levels(" max "), Some(max));
        let cfg = game::camp_upgrades::CampUpgradesConfig::load_default().expect("camp config loads");
        use game::camp_upgrades::UpgradeLine;
        assert_eq!(max.walls, cfg.max_level(UpgradeLine::Walls));
        assert_eq!(max.guards, cfg.max_level(UpgradeLine::Guards));
        assert_eq!(max.workshop, cfg.max_level(UpgradeLine::Workshop));
        assert_eq!(max.traders, cfg.max_level(UpgradeLine::Traders));
        assert_eq!(max.gunsmith, cfg.max_level(UpgradeLine::Gunsmith));
        assert!(parse_camp_levels("maximum").is_none());
    }

    #[test]
    fn test_parse_camp_levels() {
        assert_eq!(
            parse_camp_levels("1,2,3,4"),
            Some(CampLevels {
                walls: 1,
                guards: 2,
                workshop: 3,
                traders: 4,
                gunsmith: 0,
            })
        );
        assert_eq!(
            parse_camp_levels("0, 1, 0, 2"),
            Some(CampLevels {
                walls: 0,
                guards: 1,
                workshop: 0,
                traders: 2,
                gunsmith: 0,
            })
        );
        assert_eq!(
            parse_camp_levels("1,2,3,4,2"),
            Some(CampLevels {
                walls: 1,
                guards: 2,
                workshop: 3,
                traders: 4,
                gunsmith: 2,
            })
        );
        assert_eq!(parse_camp_levels("invalid"), None);
        assert_eq!(parse_camp_levels("1,2,3"), None);
        assert_eq!(parse_camp_levels("1,2,3,4,5,6"), None);

        let args = EngineArgs::parse(vec!["--camp-levels=3,2,1,0".to_string()]);
        init(&args);
        assert_eq!(
            override_levels(),
            Some(CampLevels {
                walls: 3,
                guards: 2,
                workshop: 1,
                traders: 0,
                gunsmith: 0,
            })
        );
        set_override_levels(None);
    }

    #[test]
    fn night_look_wiring_sync_caches_levels_and_look() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let damaged = CampNightLook { wall: world::WallLook::Damaged, red_smoke: false };
        assert!(view.sync_props_night(&site, lvl, damaged));
        assert!(!view.sync_props_night(&site, lvl, damaged));
        let breached = CampNightLook { wall: world::WallLook::Breached, red_smoke: false };
        assert!(view.sync_props_night(&site, lvl, breached));
    }

    #[test]
    fn night_look_wiring_breached_has_fewer_props_than_whole() {
        let site = dummy_site();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let mut view = CampUpgradeView::new();
        view.sync_props_night(&site, lvl, CampNightLook::default());
        let whole_count = view.props().len();
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Breached, red_smoke: false });
        assert!(view.props().len() < whole_count);
    }

    #[test]
    fn pen_wiring_level_zero_has_both_pens_with_colliders() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        view.sync_props(&site, CampLevels::default());
        for model in ["camp_stable", "camp_kennel"] {
            assert_eq!(view.props().iter().filter(|p| p.model == model).count(), 1, "{model} at level 0");
        }
        let cube = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 2.0, -1.0],
            [-1.0, 2.0, -1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
            [-1.0, 2.0, 1.0],
        ];
        let mut physics = PhysicsWorld::new();
        view.sync_colliders(&mut physics, |_| vec![cube.clone()]);
        assert_eq!(view.colliders().len(), view.props().len(), "the pens collide like the walls");
    }

    #[test]
    fn night_look_wiring_red_smoke_adds_one_prop() {
        let site = dummy_site();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let mut view = CampUpgradeView::new();
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Whole, red_smoke: false });
        assert_eq!(view.props().iter().filter(|p| p.model == "camp_red_smoke").count(), 0);
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Whole, red_smoke: true });
        assert_eq!(view.props().iter().filter(|p| p.model == "camp_red_smoke").count(), 1);
    }
}
