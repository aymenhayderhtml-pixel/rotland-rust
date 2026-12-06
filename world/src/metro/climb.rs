//! R43-01: New Halden climbable towers — picking, stop-off floors, stairwells, roof hatches and mast.
//! Pure logic, no GPU.

use std::cell::RefCell;
use std::rc::Rc;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use crate::biome::BiomeId;
use crate::loot::LootSpot;
use crate::metro::config::SetbackSpec;
use crate::metro::layout::{MetroLayout, Reserved};
use crate::metro::loot_helpers::in_chunk;
use crate::metro::place::MetroSite;
use crate::metro::state::MetroWorld;
use crate::metro::styles::{StyleDef, default_styles, style_for};
use crate::metro::towers::{TowerKind, TowerSpot};
use crate::poi::PoiInstance;
use crate::random::DotnetRandom;
use crate::scatter::PropInstance;

pub use crate::metro::climb_hulls::climb_hull_boxes;

const DEFAULT_FLOOR_HEIGHT: f32 = 3.8; // data: metro.json floorHeight
const LANDMARK_MAST_DECK_HEIGHT: f32 = 0.2; // new: DECISIONS 2026-11-27 (landmarks.py roof_deck top = 0.20)
const HATCH_CLEAR_STEP_M: f32 = 1.0; // new: DECISIONS 2026-11-27 (step off toward shaft-free +X side)
const MAST_PLATFORM_SLAB_T: f32 = 0.22; // new: DECISIONS 2026-11-27 (landmarks.py pz..pz+0.22)
const MAST_RAIL_TOP: f32 = 1.45; // new: DECISIONS 2026-11-27 (landmarks.py pz+1.25 + 0.20)
const MAST_RAIL_HALF_T: f32 = 0.05; // new: DECISIONS 2026-11-27
const FNV_OFFSET: u32 = 2_166_136_261; // new: DECISIONS 2026-11-26
const FNV_PRIME: u32 = 16_777_619; // new: DECISIONS 2026-11-26

mod chunk;
mod config;
mod stops;
mod towers;
mod types;

pub use chunk::{climb_in_chunk, climb_in_chunk_with};
pub(crate) use chunk::module_size_at;
pub use config::{ClimbConfig, ClimbTowersCount, FloorCrateEntry, MastConfig, StopFloorsConfig, StopKindWeight};
pub use towers::{climb_towers, roof_deck_y};
pub use types::{ClimbBox, ClimbChunk, ClimbKind, ClimbLadder, ClimbTower, StopKind};
use chunk::mix_seed;
use stops::{pick_stop_floors, pick_weighted_stop};
