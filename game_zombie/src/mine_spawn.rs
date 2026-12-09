//! Deterministic mine zombie spawn point selection (MINE-7).
//!
//! Pure logic: from the mine layout (`world::mine::MineConfig`) and the `zombies` block of
//! `data/mine.json`, pick spaced spawn points in halls, rooms and drift ends. Entrance/outside
//! parts and points too close to the mouth are never used; deeper levels get more target points.
//! The same seed always gives the same points. Rotland turns these local points into world
//! positions and drives the normal zombie system.

use glam::Vec3;
use serde::Deserialize;
use world::mine::{part_index, MineConfig, NodeKind, TunnelStyle};
use world::random::DotnetRandom;

/// The `zombies` block of `data/mine.json`: counts, spacing, awake cap and respawn days.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineZombieConfig {
    /// No spawn point is this close to the entrance mouth (in addition to `game.outsideParts`).
    pub min_from_entrance_m: f32,
    /// Minimum distance between two selected spawn points.
    pub spacing_m: f32,
    /// Most mine zombies active near the player at once.
    pub max_awake: u32,
    /// A killed mine zombie is replaced this many game days after it died.
    pub respawn_days: u32,
    /// Zombie kind id from `data/zombies.json` (e.g. "walker").
    pub kind: String,
    /// Depth below the mouth where level 1 and level 2 end (two bands -> three levels).
    pub level_depth_m: Vec<f32>,
    /// Target spawn points on levels 1, 2 and 3 (deeper gets more); best-effort.
    pub per_level: Vec<u32>,
}

impl MineZombieConfig {
    /// Reads the `zombies` block from `data/mine.json`.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/mine.json")
            .map_err(|e| format!("data/mine.json: {e}"))?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("mine.json: {e}"))?;
        let zombies = value
            .get("zombies")
            .ok_or_else(|| "data/mine.json: missing \"zombies\" block".to_string())?;
        serde_json::from_value(zombies.clone()).map_err(|e| format!("mine.json zombies: {e}"))
    }
}

/// One selected mine zombie spawn point, in mine-local metres (the mouth is the origin).
#[derive(Clone, Debug, PartialEq)]
pub struct MineSpawnPoint {
    /// Stable id: `<node id>#<index>` (e.g. `l1hall#0`), used for save/respawn bookkeeping.
    pub id: String,
    /// Layout part index the point stands in (a node part).
    pub part: usize,
    /// Mine level, 1-based (1 = first hall, deeper = higher).
    pub level: u32,
    /// Mine-local position; the runtime raycasts this down to the cave floor.
    pub local: Vec3,
}

/// Depth band -> 1-based mine level. `bands` are the depths where level 1 and level 2 end.
fn level_for_depth(depth_below_mouth: f32, bands: &[f32]) -> u32 {
    if bands.is_empty() || depth_below_mouth < bands[0] {
        return 1;
    }
    if bands.len() < 2 || depth_below_mouth < bands[1] {
        return 2;
    }
    3
}

/// Selects the deterministic spawn points for a mine.
///
/// `outside_parts` are the part names from `game.outsideParts` (node ids or `from-to` tunnel
/// names); those parts and any point within `z.min_from_entrance_m` of the mouth are excluded.
pub fn mine_spawn_points(
    cfg: &MineConfig,
    outside_parts: &[String],
    seed: i32,
    z: &MineZombieConfig,
) -> Vec<MineSpawnPoint> {
    // Outside part indices (node ids and "from-to" tunnel names both resolve via part_index).
    let outside: std::collections::HashSet<usize> = outside_parts
        .iter()
        .filter_map(|name| part_index(cfg, name.as_str()))
        .collect();

    // Eligible node parts: halls, rooms and caverns, plus the endpoints of every drift tunnel
    // ("drift ends"). Ramps/cave middles and most junctions are not spawn anchors.
    let mut eligible: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for (i, node) in cfg.nodes.iter().enumerate() {
        if matches!(node.kind, NodeKind::Hall | NodeKind::Room | NodeKind::Cavern) {
            eligible.insert(i);
        }
    }
    for tunnel in &cfg.tunnels {
        if matches!(tunnel.style, TunnelStyle::Drift) {
            if let Some(a) = part_index(cfg, tunnel.from.as_str()) {
                eligible.insert(a);
            }
            if let Some(b) = part_index(cfg, tunnel.to.as_str()) {
                eligible.insert(b);
            }
        }
    }

    struct Candidate {
        node: usize,
        level: u32,
        pos: Vec3,
        id: String,
    }

    // Candidates in a fixed node order (HashSet is only used for membership, never iterated).
    let mut candidates: Vec<Candidate> = Vec::new();
    for (node, def) in cfg.nodes.iter().enumerate() {
        if !eligible.contains(&node) || outside.contains(&node) {
            continue;
        }
        let centre = Vec3::from_array(def.pos);
        if centre.length() < z.min_from_entrance_m {
            continue; // mouth is the local origin (0,0,0)
        }
        let level = level_for_depth(-centre.y, &z.level_depth_m);
        candidates.push(Candidate {
            node,
            level,
            pos: centre,
            id: format!("{}#0", def.id),
        });

        // Big halls/caverns get a small interior ring so a room can hold several spaced points.
        if matches!(def.kind, NodeKind::Hall | NodeKind::Cavern) {
            let hx = def.size[0] * 0.5; // data: mine.json nodes[].size (half-extents)
            let hz = def.size[2] * 0.5;
            let mut index = 1;
            for sx in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let pos = centre + Vec3::new(sx * hx, 0.0, sz * hz);
                    if pos.length() >= z.min_from_entrance_m {
                        candidates.push(Candidate {
                            node,
                            level,
                            pos,
                            id: format!("{}#{}", def.id, index),
                        });
                        index += 1;
                    }
                }
            }
        }
    }

    // Seeded permutation of the candidates (same seed -> same order).
    let mut rng = DotnetRandom::new(seed);
    let keys: Vec<f64> = (0..candidates.len()).map(|_| rng.next_double()).collect();
    let mut order: Vec<usize> = (0..candidates.len()).collect();
    order.sort_by(|&a, &b| keys[a].total_cmp(&keys[b]));

    // Greedy selection in the seeded order: per-level target caps and global min spacing.
    let level_count = z.per_level.len().max(z.level_depth_m.len() + 1);
    let mut counts = vec![0u32; level_count];
    let mut accepted: Vec<usize> = Vec::new();
    for &ci in &order {
        let cand = &candidates[ci];
        let li = (cand.level as usize).saturating_sub(1).min(z.per_level.len().saturating_sub(1));
        let cap = z.per_level.get(li).copied().unwrap_or(u32::MAX);
        if counts.get(li).copied().unwrap_or(0) >= cap {
            continue;
        }
        let too_close = accepted.iter().any(|&ai| {
            cand.pos.distance(candidates[ai].pos) < z.spacing_m
        });
        if too_close {
            continue;
        }
        accepted.push(ci);
        if let Some(slot) = counts.get_mut(li) {
            *slot += 1;
        }
    }

    let mut points: Vec<MineSpawnPoint> = accepted
        .iter()
        .map(|&ci| {
            let c = &candidates[ci];
            MineSpawnPoint {
                id: c.id.clone(),
                part: c.node,
                level: c.level,
                local: c.pos,
            }
        })
        .collect();
    // Stable output order regardless of the seeded greedy order.
    points.sort_by(|a, b| a.id.cmp(&b.id));
    points
}
