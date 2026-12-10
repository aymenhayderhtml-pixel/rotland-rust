//! The gadget numbers, read from `data/gadgets.json`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// What a gadget does once it is in the world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GadgetEffect {
    /// A grey cloud that blocks zombie sight while it lasts.
    #[default]
    Smoke,
    /// A red light on the ground that draws zombies to it.
    Flare,
    /// Beeps and pulls zombies in, then pops.
    Decoy,
    /// Holds and hurts the first zombie that steps on it.
    BearTrap,
    /// Waits until the detonator blows it up.
    C4,
    /// Blows up every placed C4 charge.
    Detonator,
}

/// One gadget kind: its item, model, timers and radii.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GadgetKindDef {
    /// Shown name.
    pub name: String,
    /// Item taken from the bag to use it.
    pub item: String,
    /// Model id in the pack.
    pub model: String,
    /// What it does.
    pub effect: GadgetEffect,
    /// Seconds in flight before it lands and goes off (throwables, 0 = placed by hand).
    pub fuse_s: f32,
    /// Seconds the effect lasts after it lands (0 = until triggered or detonated).
    pub duration_s: f32,
    /// Effect radius: smoke cloud, decoy pop, bear trap trigger.
    pub radius_m: f32,
    /// Seconds between two pulses (beeps, smoke puffs, lure noises).
    pub pulse_every_s: f32,
    /// Light reach of a flare.
    pub light_radius_m: f32,
    /// Zombies this far away are pulled to the lure.
    pub lure_radius_m: f32,
    /// Damage of one bear trap snap.
    pub damage: f32,
    /// Seconds a zombie is held by the bear trap.
    pub hold_seconds: f32,
    /// Blast radius of C4.
    pub blast_radius_m: f32,
    /// Damage at the centre of the blast.
    pub max_damage: f32,
    /// Damage fraction left at the blast edge.
    pub min_edge_frac: f32,
    /// Blast knockback.
    pub knockback: f32,
    /// Noise radius of a blast or a pop.
    pub noise_radius_m: f32,
}

/// Every gadget number (data/gadgets.json).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GadgetsConfigData {
    /// Only gadgets this close to the player run.
    pub active_range_m: f32,
    /// Throw speed of a gadget (the grenade arc).
    pub throw_speed: f32,
    /// Gravity of the thrown arc.
    pub gravity: f32,
    /// How much speed a thrown gadget keeps after one bounce.
    pub bounce_restitution: f32,
    /// Gadget kind id -> its numbers.
    pub kinds: HashMap<String, GadgetKindDef>,
}

impl Default for GadgetsConfigData {
    fn default() -> Self {
        Self {
            // data: gadgets.json activeRangeM
            active_range_m: 60.0,
            // data: gadgets.json throwSpeed
            throw_speed: 14.0,
            // data: gadgets.json gravity
            gravity: 9.8,
            // data: gadgets.json bounceRestitution
            bounce_restitution: 0.3,
            kinds: HashMap::new(),
        }
    }
}

impl GadgetsConfigData {
    /// Reads data/gadgets.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/gadgets.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the gadget numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are usable (a bad file turns gadgets off instead of panicking).
    pub fn validate(&self) -> Result<(), String> {
        if self.kinds.is_empty() {
            return Err("gadgets kinds must not be empty".to_string());
        }
        if self.active_range_m <= 0.0 || !self.active_range_m.is_finite() {
            return Err("gadgets activeRangeM must be above 0".to_string());
        }
        if self.throw_speed <= 0.0 || !self.throw_speed.is_finite() {
            return Err("gadgets throwSpeed must be above 0".to_string());
        }
        for (id, def) in &self.kinds {
            if def.item.is_empty() || def.model.is_empty() {
                return Err(format!("gadgets kind '{id}' needs an item and a model"));
            }
            if def.effect == GadgetEffect::Smoke && def.radius_m <= 0.0 {
                return Err(format!("gadgets kind '{id}' smoke needs a radius"));
            }
        }
        Ok(())
    }

    /// The kind of an item id.
    pub fn kind_for_item(&self, item: &str) -> Option<(&str, &GadgetKindDef)> {
        self.kinds
            .iter()
            .find(|(_, def)| def.item == item)
            .map(|(id, def)| (id.as_str(), def))
    }
}
