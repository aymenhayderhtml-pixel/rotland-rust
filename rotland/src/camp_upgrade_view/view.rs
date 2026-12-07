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
