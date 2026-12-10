//! The live gadgets (placed effects and thrown ones in flight) and the `gadgets` save.

use glam::Vec3;
use serde_json::json;

use super::config::{GadgetEffect, GadgetKindDef, GadgetsConfigData};
use crate::grenade::{ActiveGrenade, step_grenade};

/// Save key for the placed gadgets.
pub const GADGETS_SAVE_ID: &str = "gadgets";

/// One zombie (or other thing) a gadget may react to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GadgetTarget {
    pub id: u64,
    pub position: Vec3,
}

/// One gadget that landed and is now doing its job in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Gadget {
    pub id: u64,
    /// Gadget kind id (a key of `GadgetsConfigData::kinds`).
    pub kind: String,
    pub effect: GadgetEffect,
    pub position: Vec3,
    pub yaw: f32,
    /// Seconds the effect lasts (smoke, flare, decoy).
    pub seconds_left: f32,
    /// Effect radius kept from the data at landing time.
    pub radius_m: f32,
    /// Countdown to the next pulse (beep, smoke puff, lure noise).
    pub pulse_timer: f32,
    /// A bear trap that snapped shut.
    pub triggered: bool,
    /// The zombie a bear trap holds.
    pub held_zombie: Option<u64>,
    /// Seconds the bear trap still holds.
    pub hold_left: f32,
}

/// One throwable in flight: its kind and the grenade physics it reuses.
#[derive(Clone, Debug, PartialEq)]
pub struct FlyingGadget {
    pub kind: String,
    pub grenade: ActiveGrenade,
}

/// Every gadget in the world, with ids that stay unique across saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gadgets {
    pub list: Vec<Gadget>,
    pub flying: Vec<FlyingGadget>,
    next_id: u64,
}

impl Gadgets {
    /// Puts a landed gadget of `kind` into the world. Returns its id.
    pub fn activate(&mut self, kind: &str, def: &GadgetKindDef, position: Vec3, yaw: f32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.list.push(Gadget {
            id,
            kind: kind.to_string(),
            effect: def.effect,
            position,
            yaw,
            seconds_left: def.duration_s,
            radius_m: def.radius_m,
            pulse_timer: 0.0,
            triggered: false,
            held_zombie: None,
            hold_left: 0.0,
        });
        id
    }

    /// Throws a gadget: it flies on the grenade arc until its fuse ends.
    pub fn throw(&mut self, kind: &str, grenade: ActiveGrenade) {
        self.flying.push(FlyingGadget {
            kind: kind.to_string(),
            grenade,
        });
    }

    /// Steps every gadget in flight and lands the ones whose fuse ended.
    /// Returns the (kind, position) of each landed gadget.
    pub fn step_throws(
        &mut self,
        cfg: &GadgetsConfigData,
        dt: f32,
        raycast: impl Fn(Vec3, Vec3, f32) -> Option<(Vec3, Vec3)>,
    ) -> Vec<(String, Vec3)> {
        let mut landed = Vec::new();
        let mut kept = Vec::with_capacity(self.flying.len());
        for mut f in self.flying.drain(..) {
            let boom = step_grenade(
                &mut f.grenade,
                dt,
                cfg.gravity,
                cfg.bounce_restitution,
                &raycast,
            );
            if boom {
                landed.push((f.kind, f.grenade.position));
            } else {
                kept.push(f);
            }
        }
        self.flying = kept;
        for (kind, position) in &landed {
            if let Some(def) = cfg.kinds.get(kind) {
                self.activate(kind, def, *position, 0.0);
            }
        }
        landed
    }

    /// True when a smoke cloud covers `point` (used to blind the zombies).
    pub fn smoke_covers(&self, point: Vec3) -> bool {
        self.list.iter().any(|g| {
            g.effect == GadgetEffect::Smoke && g.position.distance(point) <= g.radius_m
        })
    }

    /// True when at least one C4 charge lies in the world.
    pub fn has_c4(&self) -> bool {
        self.list.iter().any(|g| g.effect == GadgetEffect::C4)
    }

    /// True when no gadget is placed or flying.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty() && self.flying.is_empty()
    }

    /// The save value stored under [`GADGETS_SAVE_ID`].
    pub fn to_save(&self) -> serde_json::Value {
        let gadgets: Vec<serde_json::Value> = self
            .list
            .iter()
            .map(|g| {
                json!({
                    "id": g.id,
                    "kind": g.kind,
                    "effect": g.effect,
                    "radius": g.radius_m,
                    "pos": [g.position.x, g.position.y, g.position.z],
                    "yaw": g.yaw,
                    "left": g.seconds_left,
                    "triggered": g.triggered,
                    "hold": g.hold_left,
                })
            })
            .collect();
        json!({ "nextId": self.next_id, "gadgets": gadgets })
    }

    /// Restores the placed gadgets. Bad entries are skipped.
    pub fn load_save(&mut self, value: &serde_json::Value) {
        self.list.clear();
        self.flying.clear();
        let mut max_id = 0u64;
        if let Some(arr) = value.get("gadgets").and_then(|v| v.as_array()) {
            for entry in arr {
                let Some(kind) = entry.get("kind").and_then(|v| v.as_str()) else {
                    continue;
                };
                let axis = |i: usize| {
                    entry
                        .get("pos")
                        .and_then(|p| p.get(i))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0) as f32
                };
                let id = entry.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                max_id = max_id.max(id);
                let effect = entry
                    .get("effect")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();
                self.list.push(Gadget {
                    id,
                    kind: kind.to_string(),
                    effect,
                    position: Vec3::new(axis(0), axis(1), axis(2)),
                    yaw: entry.get("yaw").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    seconds_left: entry.get("left").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    radius_m: entry.get("radius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    pulse_timer: 0.0,
                    triggered: entry.get("triggered").and_then(|v| v.as_bool()).unwrap_or(false),
                    held_zombie: None,
                    hold_left: entry.get("hold").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                });
            }
        }
        self.next_id = max_id + 1;
    }
}
