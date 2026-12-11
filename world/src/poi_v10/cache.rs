//! Landmarks computed once per world seed, handed out per chunk.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use glam::{IVec2, Vec3};

use crate::generator::WorldGenerator;
use crate::poi::PoiInstance;

type Table = Arc<Vec<PoiInstance>>;
static TABLES: OnceLock<Mutex<HashMap<i32, Table>>> = OnceLock::new();

fn tables() -> &'static Mutex<HashMap<i32, Table>> {
    TABLES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Keeps the landmarks of one world seed.
pub fn store(seed: i32, pois: Vec<PoiInstance>) {
    if let Ok(mut map) = tables().lock() {
        map.insert(seed, Arc::new(pois));
    }
}

/// The landmarks whose spot lies in chunk `coord`. Empty when none were stored for `seed`.
pub fn chunk_pois(seed: i32, coord: IVec2) -> Vec<PoiInstance> {
    let Ok(map) = tables().lock() else {
        return Vec::new();
    };
    let Some(all) = map.get(&seed) else {
        return Vec::new();
    };
    all.iter().filter(|p| chunk_of(p.position) == coord).cloned().collect()
}

fn chunk_of(p: Vec3) -> IVec2 {
    let size = WorldGenerator::CHUNK_SIZE;
    IVec2::new((p.x / size).floor() as i32, (p.z / size).floor() as i32)
}
