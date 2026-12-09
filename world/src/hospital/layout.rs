//! The hospital room graph and its box geometry (V10 W4A). Parts are room indices in data order;
//! doors and stairs are the graph edges. This is the pure layout the inside mode walks: which room
//! holds a point, how many door/stair steps apart two rooms are, and the box of each room.

use glam::Vec3;

use super::config::{HospitalConfig, RoomDef};

/// Small tolerance for points on a room boundary.
const EPS: f32 = 1e-3;

/// Hospital-local metres to a room's floor height.
pub fn room_floor(cfg: &HospitalConfig, room: &RoomDef) -> f32 {
    room.floor as f32 * cfg.floor_height_m
}

/// The box (min, max) of one room, floor to ceiling.
pub fn room_bounds(cfg: &HospitalConfig, part: usize) -> (Vec3, Vec3) {
    let r = &cfg.rooms[part];
    let y = room_floor(cfg, r);
    (
        Vec3::new(r.rect[0], y, r.rect[1]),
        Vec3::new(r.rect[2], y + cfg.room_height_m, r.rect[3]),
    )
}

/// Number of graph parts (the rooms plus the exterior shell).
pub fn part_count(cfg: &HospitalConfig) -> usize {
    cfg.rooms.len() + 1
}

/// The exterior shell is its own part after the rooms: drawn from outside only, and no door or
/// stair reaches it, so inside mode never draws it.
pub fn shell_part(cfg: &HospitalConfig) -> usize {
    cfg.rooms.len()
}

/// The room whose box holds the hospital-local point, in data order. The vertical span is one
/// whole storey (not just the room height), so the staircase has no gap between floors.
pub fn part_at(cfg: &HospitalConfig, local: Vec3) -> Option<usize> {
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
pub fn part_index(cfg: &HospitalConfig, name: &str) -> Option<usize> {
    if name == "shell" {
        return Some(shell_part(cfg));
    }
    cfg.rooms.iter().position(|r| r.id == name)
}

/// The name of a part.
pub fn part_name(cfg: &HospitalConfig, part: usize) -> String {
    if part == shell_part(cfg) {
        return "shell".into();
    }
    cfg.rooms
        .get(part)
        .map_or_else(String::new, |r| r.id.clone())
}

/// Parts joined to this room: its doors and stairs.
pub fn neighbours(cfg: &HospitalConfig, part: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for d in &cfg.doors {
        let (a, b) = (part_index(cfg, &d.a), part_index(cfg, &d.b));
        match (a, b) {
            (Some(a), Some(b)) if a == part || b == part => out.push(if a == part { b } else { a }),
            _ => {}
        }
    }
    for s in &cfg.stairs {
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

/// Per part: can it be reached from `start` by doors and stairs?
pub fn reachable_from(cfg: &HospitalConfig, start: &str) -> Vec<bool> {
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
pub fn hops_from(cfg: &HospitalConfig, start: usize) -> Vec<usize> {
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

/// True when a door joins the two rooms (on any floor).
pub fn are_joined(cfg: &HospitalConfig, a: usize, b: usize) -> bool {
    neighbours(cfg, a).contains(&b)
}

/// The room graph through the generic inside-world interface.
pub struct HospitalLayout<'a> {
    cfg: &'a HospitalConfig,
}

impl<'a> HospitalLayout<'a> {
    pub fn new(cfg: &'a HospitalConfig) -> Self {
        Self { cfg }
    }
}

impl crate::inside_world::InsideLayout for HospitalLayout<'_> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> HospitalConfig {
        HospitalConfig::load().expect("data/hospital.json")
    }

    #[test]
    fn every_room_is_reachable_from_the_entrance() {
        let c = cfg();
        let seen = reachable_from(&c, &c.entrance);
        // The exterior shell is its own part and is never reached by a door, so only the rooms
        // must be reachable.
        for (i, ok) in seen.iter().take(c.rooms.len()).enumerate() {
            assert!(
                *ok,
                "room '{}' cannot be reached from '{}'",
                c.rooms[i].id, c.entrance
            );
        }
    }

    #[test]
    fn stairs_join_the_two_floors() {
        let c = cfg();
        for s in &c.stairs {
            let lo = part_index(&c, &s.lower).expect("lower stair room");
            let hi = part_index(&c, &s.upper).expect("upper stair room");
            assert_eq!(
                c.rooms[hi].floor,
                c.rooms[lo].floor + 1,
                "stairs go up one floor"
            );
            assert!(are_joined(&c, lo, hi));
        }
        // A room on the first floor is still reachable from the entrance, through the stairs.
        let seen = reachable_from(&c, &c.entrance);
        assert!(
            c.rooms
                .iter()
                .enumerate()
                .any(|(i, r)| r.floor > 0 && seen[i])
        );
    }

    #[test]
    fn a_point_is_in_the_room_that_holds_it() {
        let c = cfg();
        let r = &c.rooms[0];
        let y = room_floor(&c, r);
        let mid = Vec3::new(
            (r.rect[0] + r.rect[2]) * 0.5,
            y + 1.0,
            (r.rect[1] + r.rect[3]) * 0.5,
        );
        assert_eq!(part_at(&c, mid), Some(0));
        // Above the top floor is nobody's room.
        let above = Vec3::new(mid.x, y + c.floor_height_m + 0.5, mid.z);
        assert_eq!(part_at(&c, above), None);
    }

    #[test]
    fn the_portal_is_the_street_door() {
        let c = cfg();
        let r = c.room(&c.entrance).expect("entrance");
        assert!(
            (c.portal[0] - r.rect[0]).abs() < 1e-3,
            "the portal is on the entrance's street face"
        );
        assert!(
            (c.portal[2] - (r.rect[1] + r.rect[3]) * 0.5).abs() < 1e-3,
            "the portal is in the middle of it"
        );
    }
}
