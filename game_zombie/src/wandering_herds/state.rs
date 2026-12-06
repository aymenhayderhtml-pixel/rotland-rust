//! Group state and save/load records for wandering mega-herds.

use glam::Vec2;
use serde::{Deserialize, Serialize};

pub const MEGA_HERD_SAVE_VERSION: u32 = 1;

/// One wandering mega-herd tracked as cheap group data when far, and real zombies when near.
#[derive(Clone, Debug, PartialEq)]
pub struct MegaHerd {
    pub id: u32,
    pub position: Vec2,
    /// Heading in radians using Godot yaw convention: forward = `(-sin(yaw), -cos(yaw))`.
    pub heading: f32,
    pub speed: f32,
    pub route_nodes: Vec<usize>,
    pub route_cursor: usize,
    pub goal_node: usize,
    pub lure_target: Option<Vec2>,
    pub lure_timer: f32,
    pub active: bool,
    /// Members currently represented as cheap group data (not spawned as real entities).
    pub virtual_reserve: u32,
    /// Members currently spawned as living real zombie entities.
    pub spawned_real: u32,
}

impl MegaHerd {
    /// Total living members (spawned real zombies + unspawned virtual reserve).
    pub fn total_size(&self) -> u32 {
        self.virtual_reserve.saturating_add(self.spawned_real)
    }

    pub fn is_lured(&self) -> bool {
        self.lure_target.is_some() && self.lure_timer > 0.0
    }
}

/// Serializable snapshot of a single mega-herd for `systems.extra["mega_herds"]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MegaHerdRecord {
    pub id: u32,
    pub position: [f32; 2],
    pub heading: f32,
    pub size: u32,
    pub speed: f32,
    pub goal_node: usize,
    pub lure_target: Option<[f32; 2]>,
    pub lure_timer: f32,
}

/// Serializable state of all mega-herds; defaults cleanly when absent in old saves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MegaHerdSaveState {
    pub version: u32,
    pub herds: Vec<MegaHerdRecord>,
}

impl Default for MegaHerdSaveState {
    fn default() -> Self {
        Self {
            version: MEGA_HERD_SAVE_VERSION,
            herds: Vec::new(),
        }
    }
}

/// Converts a 2D XZ direction into Godot yaw (`forward = (-sin yaw, -cos yaw)`).
pub fn yaw_from_dir(dir: Vec2) -> f32 {
    if dir.length_squared() < 1e-8 {
        0.0
    } else {
        (-dir.x).atan2(-dir.y)
    }
}

/// Converts a Godot yaw into a unit 2D XZ direction `(x, z)`.
pub fn dir_from_yaw(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}
