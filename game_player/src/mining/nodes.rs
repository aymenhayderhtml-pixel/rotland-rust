//! Ore rocks: one rock per ore spot of the mine. A pickaxe strike counts a hit; the last hit breaks
//! the rock, gives its ore and hides it until `respawnDays` later, when it stands again at full hits.

use glam::Vec3;
use serde_json::Value;
use world::mine::Ore;

use super::{ore_key, save, MiningConfig};

/// One ore rock in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct OreNode {
    /// Stable id: ore key and spot index, e.g. `ore_coal_3`.
    pub id: String,
    pub ore: Ore,
    /// World position in metres.
    pub position: Vec3,
    /// Hits still needed while the rock stands.
    pub hits_left: u32,
    /// Hits that break a standing rock.
    pub full_hits: u32,
    /// Game day the rock broke; None while it has never broken.
    pub broken_day: Option<u32>,
}

/// What one pickaxe strike did.
#[derive(Clone, Debug, PartialEq)]
pub struct MineHit {
    pub node_id: String,
    pub ore: Ore,
    /// True when this strike broke the rock.
    pub broke: bool,
    /// Hits still needed after this strike (0 once broken).
    pub hits_left: u32,
    /// (item id, count) given by breaking the rock. None for plain hits.
    pub yielded: Option<(String, u32)>,
}

/// All ore rocks of a mine with the numbers they use.
#[derive(Clone, Debug)]
pub struct OreNodes {
    cfg: MiningConfig,
    seed: u64,
    nodes: Vec<OreNode>,
}

impl OreNodes {
    /// One rock per ore spot, in spot order. A spot whose ore has no numbers in the config gets no rock.
    pub fn new(spots: &[(Ore, Vec3)], seed: u64, cfg: MiningConfig) -> Self {
        let nodes = spots
            .iter()
            .enumerate()
            .filter_map(|(i, &(ore, position))| {
                let hits = cfg.def(ore)?.hits;
                Some(OreNode {
                    id: format!("ore_{}_{}", ore_key(ore), i),
                    ore,
                    position,
                    hits_left: hits,
                    full_hits: hits,
                    broken_day: None,
                })
            })
            .collect();
        Self { cfg, seed, nodes }
    }

    /// Every rock, broken or not.
    pub fn nodes(&self) -> &[OreNode] {
        &self.nodes
    }

    /// The numbers in use.
    pub fn config(&self) -> &MiningConfig {
        &self.cfg
    }

    /// True while a broken rock is still hidden on `now_day`.
    pub fn is_broken(&self, node: &OreNode, now_day: u32) -> bool {
        node.broken_day
            .is_some_and(|d| now_day < d.saturating_add(self.cfg.respawn_days))
    }

    /// Makes every rock that has regrown by `now_day` stand again at full hits.
    pub fn refresh(&mut self, now_day: u32) {
        let respawn = self.cfg.respawn_days;
        for node in &mut self.nodes {
            if node.broken_day.is_some_and(|d| now_day >= d.saturating_add(respawn)) {
                node.broken_day = None;
                node.hits_left = node.full_hits;
            }
        }
    }

    /// One swing from `swing_pos` along `swing_dir`. Only the mining weapon mines: it hits the nearest
    /// standing rock that is within reach and in front of the swing. None when nothing was hit.
    pub fn strike(&mut self, swing_pos: Vec3, swing_dir: Vec3, weapon_id: &str, now_day: u32) -> Option<MineHit> {
        if weapon_id != self.cfg.weapon {
            return None;
        }
        let dir = swing_dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        self.refresh(now_day);
        let mut best: Option<(f32, usize)> = None;
        for (i, node) in self.nodes.iter().enumerate() {
            if self.is_broken(node, now_day) {
                continue;
            }
            let to = node.position - swing_pos;
            let dist = to.length();
            if dist <= 0.0 || dist > self.cfg.reach_m || to.dot(dir) / dist < self.cfg.front_cos {
                continue;
            }
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, i));
            }
        }
        let (_, i) = best?;
        let ore = self.nodes[i].ore;
        let def = self.cfg.def(ore)?;
        let (item, range) = (def.item.clone(), def.yield_range);
        let node = &mut self.nodes[i];
        node.hits_left = node.hits_left.saturating_sub(1);
        if node.hits_left > 0 {
            return Some(MineHit {
                node_id: node.id.clone(),
                ore,
                broke: false,
                hits_left: node.hits_left,
                yielded: None,
            });
        }
        node.broken_day = Some(now_day);
        let count = roll_yield(self.seed, &node.id, now_day, range);
        Some(MineHit {
            node_id: node.id.clone(),
            ore,
            broke: true,
            hits_left: 0,
            yielded: Some((item, count)),
        })
    }

    /// The save value: broken rocks with the day they broke.
    pub fn to_save(&self) -> Value {
        let broken: Vec<(String, u32)> = self
            .nodes
            .iter()
            .filter_map(|n| n.broken_day.map(|d| (n.id.clone(), d)))
            .collect();
        save::to_save(&broken)
    }

    /// Loads broken rocks from a save value. Rocks not listed stand at full hits.
    pub fn from_save(&mut self, data: &Value) {
        for node in &mut self.nodes {
            node.broken_day = None;
            node.hits_left = node.full_hits;
        }
        for (id, day) in save::from_save(data) {
            if let Some(node) = self.nodes.iter_mut().find(|n| n.id == id) {
                node.broken_day = Some(day);
                node.hits_left = 0;
            }
        }
    }
}

/// Items a broken rock yields: a value in [min, max] from a hash of the seed, the rock id and the day,
/// so the same seed and day always give the same yield.
pub fn roll_yield(seed: u64, id: &str, day: u32, range: [u32; 2]) -> u32 {
    let [min, max] = range;
    if max <= min {
        return min;
    }
    // new: DECISIONS 2026-12-08 (mine): FNV-1a hash of the rock id, mixed with the seed and the day
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ seed; // new: DECISIONS 2026-12-08 (mine): FNV offset basis
    for b in id.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3); // new: DECISIONS 2026-12-08 (mine): FNV prime
    }
    h ^= u64::from(day);
    h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15); // new: DECISIONS 2026-12-08 (mine): golden ratio mix
    h ^= h >> 29; // new: DECISIONS 2026-12-08 (mine): mix shift
    min + (h % u64::from(max - min + 1)) as u32
}
