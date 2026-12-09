//! What stands inside the hospital (V10 W4A): furniture, loot containers, zombie spawn points and
//! lamps, all in hospital-local metres and all deterministic from the world seed.

use glam::Vec3;

use super::config::HospitalConfig;
use super::layout::room_floor;
use crate::random::DotnetRandom;

/// One drawn piece of furniture: its model, the room it stands in, where it stands and its yaw.
#[derive(Debug, Clone, PartialEq)]
pub struct HospitalProp {
    pub model: String,
    pub part: usize,
    pub local: Vec3,
    pub yaw: f32,
}

/// One searchable container: the model drawn, the loot table, the room and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerPlace {
    pub model: String,
    pub table: String,
    pub part: usize,
    pub local: Vec3,
    pub yaw: f32,
}

/// One zombie spawn point in hospital-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnPoint {
    pub id: String,
    pub part: usize,
    pub local: Vec3,
}

/// The yaw that faces (dx, dz): forward = (-sin yaw, -cos yaw), so facing +X is yaw -PI/2.
pub fn yaw_facing(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}

/// A stable seed for one room's placements.
fn room_seed(seed: i32, part: usize) -> i32 {
    seed.wrapping_mul(1_000_003) // data: hospital.json rooms
        .wrapping_add((part as i32).wrapping_mul(7919)) // data: hospital.json rooms
}

/// The centre of a room's rect in x/z.
fn room_centre(cfg: &HospitalConfig, part: usize) -> (f32, f32) {
    let r = &cfg.rooms[part];
    ((r.rect[0] + r.rect[2]) * 0.5, (r.rect[1] + r.rect[3]) * 0.5)
}

/// A point in a room at fraction `t` (0..1) along its long axis and `side` (-1..1) across it.
fn room_point(cfg: &HospitalConfig, part: usize, t: f32, side: f32, inset: f32) -> Vec3 {
    let r = &cfg.rooms[part];
    let y = room_floor(cfg, r);
    let (w, d) = (r.rect[2] - r.rect[0], r.rect[3] - r.rect[1]);
    let (x, z) = if w >= d {
        let x = r.rect[0] + inset + (w - 2.0 * inset) * t;
        let z = (r.rect[1] + r.rect[3]) * 0.5 + side * (d * 0.5 - inset).max(0.0);
        (x, z)
    } else {
        let z = r.rect[1] + inset + (d - 2.0 * inset) * t;
        let x = (r.rect[0] + r.rect[2]) * 0.5 + side * (w * 0.5 - inset).max(0.0);
        (x, z)
    };
    Vec3::new(x, y, z)
}

/// The yaw facing the room centre from a point.
fn yaw_to_centre(cfg: &HospitalConfig, part: usize, at: Vec3) -> f32 {
    let (cx, cz) = room_centre(cfg, part);
    yaw_facing(cx - at.x, cz - at.z)
}

/// The furniture of every room, from the dress rules.
pub fn dress(cfg: &HospitalConfig, seed: i32) -> Vec<HospitalProp> {
    let mut out = Vec::new();
    for (part, r) in cfg.rooms.iter().enumerate() {
        let Some(rule) = cfg.dress.iter().find(|d| d.kind == r.kind) else {
            continue;
        };
        let mut rng = DotnetRandom::new(room_seed(seed, part));
        let mut placed = 0;
        for p in &rule.props {
            for _ in 0..p.count {
                let t = (placed as f32 + 1.0) / (count_for(cfg, &r.kind) + 1) as f32;
                let jitter = rng.next_double() as f32 * cfg.prop_place.jitter_m * 2.0
                    - cfg.prop_place.jitter_m;
                let side = if placed % 2 == 0 { -0.5 } else { 0.5 };
                let inset = p.inset_m.max(cfg.prop_place.min_inset_m);
                let m = cfg.prop_place.edge_margin_m;
                let at = room_point(cfg, part, (t + jitter).clamp(m, 1.0 - m), side, inset);
                out.push(HospitalProp {
                    model: p.model.clone(),
                    part,
                    local: at,
                    yaw: yaw_to_centre(cfg, part, at),
                });
                placed += 1;
            }
        }
    }
    out
}

/// Total furniture count of a room kind (for even spacing).
fn count_for(cfg: &HospitalConfig, kind: &str) -> usize {
    cfg.dress
        .iter()
        .find(|d| d.kind == kind)
        .map_or(0, |d| d.props.iter().map(|p| p.count).sum())
}

/// The loot containers of every room, from the container rules.
pub fn containers(cfg: &HospitalConfig, seed: i32) -> Vec<ContainerPlace> {
    let mut out = Vec::new();
    for (part, r) in cfg.rooms.iter().enumerate() {
        let Some(rule) = cfg.containers.iter().find(|c| c.kind == r.kind) else {
            continue;
        };
        let mut rng = DotnetRandom::new(room_seed(seed ^ 0x51ED, part));
        for i in 0..rule.count {
            let t = (i as f32 + 1.0) / (rule.count + 1) as f32;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let jitter = rng.next_double() as f32 * cfg.prop_place.container_jitter_m * 2.0
                - cfg.prop_place.container_jitter_m;
            let m = cfg.prop_place.edge_margin_m;
            let at = room_point(
                cfg,
                part,
                (t + jitter).clamp(m, 1.0 - m),
                side,
                cfg.prop_place.container_inset_m,
            );
            out.push(ContainerPlace {
                model: rule.model.clone(),
                table: rule.table.clone(),
                part,
                local: at,
                yaw: yaw_to_centre(cfg, part, at),
            });
        }
    }
    out
}

/// Zombie spawn points: `perKind` points of every room kind, spread along the room.
pub fn spawn_points(cfg: &HospitalConfig, seed: i32) -> Vec<SpawnPoint> {
    let mut out = Vec::new();
    for (part, r) in cfg.rooms.iter().enumerate() {
        let count = cfg.zombies.per_kind.get(&r.kind).copied().unwrap_or(0) as usize;
        if count == 0 || r.id == cfg.entrance {
            continue;
        }
        let mut rng = DotnetRandom::new(room_seed(seed ^ 0x2B17, part));
        for i in 0..count {
            let t = (i as f32 + 1.0) / (count + 1) as f32;
            let side = rng.next_double() as f32 * cfg.prop_place.spawn_side_m * 2.0
                - cfg.prop_place.spawn_side_m;
            let at = room_point(cfg, part, t, side, cfg.zombies.inset_m);
            out.push(SpawnPoint {
                id: format!("{}-{i}", r.id),
                part,
                local: at,
            });
        }
    }
    out
}

/// Lamp positions in hospital-local metres: one row per room along its long axis, under the ceiling.
pub fn local_lamps(cfg: &HospitalConfig) -> Vec<Vec3> {
    let mut out = Vec::new();
    for r in &cfg.rooms {
        let y = room_floor(cfg, r) + cfg.room_height_m - cfg.lamps.ceiling_m;
        let (w, d) = (r.rect[2] - r.rect[0], r.rect[3] - r.rect[1]);
        let (len, along_x) = if w >= d { (w, true) } else { (d, false) };
        let count = ((len / cfg.lamps.spacing_m.max(1.0)).floor() as usize + 1).max(1);
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            let p = if along_x {
                Vec3::new(r.rect[0] + w * t, y, (r.rect[1] + r.rect[3]) * 0.5)
            } else {
                Vec3::new((r.rect[0] + r.rect[2]) * 0.5, y, r.rect[1] + d * t)
            };
            out.push(p);
        }
    }
    out
}
