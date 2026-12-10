//! The mall room graph and its box geometry (V10 W6 W4D). Parts are room indices in data order;
//! doors and escalators are the graph edges. This is the pure layout the inside mode walks: which
//! room holds a point, how many door/escalator steps apart two rooms are, and the box of each room.

use glam::Vec3;

use super::config::{MallConfig, RoomDef};

/// Small tolerance for points on a room boundary.
const EPS: f32 = 1e-3;

/// Mall-local metres to a room's floor height.
pub fn room_floor(cfg: &MallConfig, room: &RoomDef) -> f32 {
    room.floor as f32 * cfg.floor_height_m
}

/// The box (min, max) of one room, floor to ceiling.
pub fn room_bounds(cfg: &MallConfig, part: usize) -> (Vec3, Vec3) {
    let r = &cfg.rooms[part];
    let y = room_floor(cfg, r);
    (
        Vec3::new(r.rect[0], y, r.rect[1]),
        Vec3::new(r.rect[2], y + cfg.room_height_m, r.rect[3]),
    )
}

/// Number of graph parts (the rooms plus the exterior shell).
pub fn part_count(cfg: &MallConfig) -> usize {
    cfg.rooms.len() + 1
}

/// The exterior shell is its own part after the rooms: drawn from outside only, and no door or
/// escalator reaches it, so inside mode never draws it.
pub fn shell_part(cfg: &MallConfig) -> usize {
    cfg.rooms.len()
}

/// The room whose box holds the mall-local point, in data order. The vertical span is one whole
/// storey (not just the room height), so the escalator has no gap between floors.
pub fn part_at(cfg: &MallConfig, local: Vec3) -> Option<usize> {
    cfg.rooms.iter().position(|r| {
        let y = room_floor(cfg, r);
        local.x >= r.rect[0] - EPS
            && local.x < r.rect[2]
            && local.z >= r.rect[1] - EPS
            && local.z < r.rect[3]
            && local.y >= y - EPS
            && local.y < y + cfg.floor_height_m
    })
}

/// The room with this id (or "shell").
pub fn part_index(cfg: &MallConfig, name: &str) -> Option<usize> {
    if name == "shell" {
        return Some(shell_part(cfg));
    }
    cfg.rooms.iter().position(|r| r.id == name)
}

/// The name of a part.
pub fn part_name(cfg: &MallConfig, part: usize) -> String {
    if part == shell_part(cfg) {
        return "shell".into();
    }
    cfg.rooms.get(part).map_or_else(String::new, |r| r.id.clone())
}

/// Parts joined to this room: its doors and escalators.
pub fn neighbours(cfg: &MallConfig, part: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for d in &cfg.doors {
        let (a, b) = (part_index(cfg, &d.a), part_index(cfg, &d.b));
        match (a, b) {
            (Some(a), Some(b)) if a == part || b == part => out.push(if a == part { b } else { a }),
            _ => {}
        }
    }
    for s in &cfg.escalators {
        let (a, b) = (part_index(cfg, &s.lower), part_index(cfg, &s.upper));
        match (a, b) {
            (Some(a), Some(b)) if a == part || b == part => out.push(if a == part { b } else { a }),
            _ => {}
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Per part: can it be reached from `start` by doors and escalators?
pub fn reachable_from(cfg: &MallConfig, start: &str) -> Vec<bool> {
    let mut seen = vec![false; part_count(cfg)];
    let Some(first) = part_index(cfg, start) else {
        return seen;
    };
    seen[first] = true;
    let mut stack = vec![first];
    while let Some(p) = stack.pop() {
        for q in neighbours(cfg, p) {
            if !seen[q] {
                seen[q] = true;
                stack.push(q);
            }
        }
    }
    seen
}

/// Graph steps from `start` to every part (`usize::MAX` when unreachable).
pub fn hops_from(cfg: &MallConfig, start: usize) -> Vec<usize> {
    let mut hops = vec![usize::MAX; part_count(cfg)];
    if start >= hops.len() {
        return hops;
    }
    hops[start] = 0;
    let mut queue = std::collections::VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        for q in neighbours(cfg, p) {
            if hops[q] == usize::MAX {
                hops[q] = hops[p] + 1;
                queue.push_back(q);
            }
        }
    }
    hops
}

/// True when a door or escalator joins the two rooms.
pub fn are_joined(cfg: &MallConfig, a: usize, b: usize) -> bool {
    neighbours(cfg, a).contains(&b)
}

/// The shop units (rooms that are not the entrance, the atrium, an escalator or rubble).
pub fn shop_units(cfg: &MallConfig) -> Vec<usize> {
    cfg.rooms
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            !matches!(
                r.kind.as_str(),
                "entrance" | "atrium" | "escalator" | "collapsed"
            )
        })
        .map(|(i, _)| i)
        .collect()
}

/// The room graph through the generic inside-world interface.
pub struct MallLayout<'a> {
    cfg: &'a MallConfig,
}

impl<'a> MallLayout<'a> {
    pub fn new(cfg: &'a MallConfig) -> Self {
        Self { cfg }
    }
}

impl crate::inside_world::InsideLayout for MallLayout<'_> {
    fn part_at(&self, local: Vec3) -> Option<usize> {
        part_at(self.cfg, local)
    }

    fn part_index(&self, name: &str) -> Option<usize> {
        part_index(self.cfg, name)
    }

    fn part_name(&self, part: usize) -> String {
        part_name(self.cfg, part)
    }

    fn hops_from(&self, part: usize) -> Vec<usize> {
        hops_from(self.cfg, part)
    }
}
