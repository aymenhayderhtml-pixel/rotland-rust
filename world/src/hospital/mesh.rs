//! Hospital box geometry (V10 W4A): floors, ceilings and walls of every room as one mesh block per
//! room, plus one exterior shell block. Pure: the runtime moves the mesh to world metres.
//!
//! Walls sit just inside a room's rect. A wall shared by two rooms is built once (by the lower room
//! index) with a doorway at each door; the other room only builds the part of its edge nobody else
//! covers. Triangles are written in both windings so a wall is lit from either side.

use glam::Vec3;

use super::config::{DoorDef, HospitalConfig, RoomDef};
use super::layout::{part_index, room_floor, shell_part};

/// One mesh block: indexed triangles, one colour per vertex, a box and the parts it touches.
#[derive(Clone, Debug)]
pub struct HospitalBlockMesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub colors: Vec<[f32; 3]>,
    pub bounds: (Vec3, Vec3),
    pub parts: Vec<usize>,
}

impl Default for HospitalBlockMesh {
    fn default() -> Self {
        Self {
            positions: Vec::new(),
            indices: Vec::new(),
            colors: Vec::new(),
            bounds: (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            parts: Vec::new(),
        }
    }
}

/// Which wall of a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    MinX,
    MaxX,
    MinZ,
    MaxZ,
}

const EDGES: [Edge; 4] = [Edge::MinX, Edge::MaxX, Edge::MinZ, Edge::MaxZ];

/// An sRGB byte channel's top value, so colours read as 0..1.
const BYTE_MAX: f32 = 255.0; // data: hospital.json colors

fn srgb(c: [u8; 3]) -> [f32; 3] {
    [
        c[0] as f32 / BYTE_MAX,
        c[1] as f32 / BYTE_MAX,
        c[2] as f32 / BYTE_MAX,
    ]
}

/// Builds one block per room (in data order) plus the exterior shell block last.
pub fn build_blocks(cfg: &HospitalConfig) -> Vec<HospitalBlockMesh> {
    let mut out: Vec<HospitalBlockMesh> = (0..cfg.rooms.len()).map(|i| room_mesh(cfg, i)).collect();
    out.push(shell_mesh(cfg));
    out
}

/// The mesh of one room: floor and ceiling slabs, four walls with doorways, and the stairs when it is
/// the lower room of a staircase.
fn room_mesh(cfg: &HospitalConfig, part: usize) -> HospitalBlockMesh {
    let r = &cfg.rooms[part];
    let fy = room_floor(cfg, r);
    let h = cfg.room_height_m;
    let t = cfg.slab_m;
    let mut b = Builder::new(vec![part]);
    if !is_upper_stair(cfg, part) {
        b.bx(
            Vec3::new(r.rect[0], fy - t, r.rect[1]),
            Vec3::new(r.rect[2], fy, r.rect[3]),
            srgb(cfg.colors.floor),
        );
    }
    if !is_lower_stair(cfg, part) {
        b.bx(
            Vec3::new(r.rect[0], fy + h, r.rect[1]),
            Vec3::new(r.rect[2], fy + h + t, r.rect[3]),
            srgb(cfg.colors.ceiling),
        );
    }
    for edge in EDGES {
        walls_on_edge(cfg, part, edge, &mut b);
    }
    if is_lower_stair(cfg, part) {
        stairs(cfg, r, fy, &mut b);
    }
    b.finish()
}

/// The exterior shell around the whole building: four walls, a floor and a roof, with the street
/// door cut in the entrance's outer wall. It is its own part, so it is drawn from outside only.
fn shell_mesh(cfg: &HospitalConfig) -> HospitalBlockMesh {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    let mut top = 0.0_f32;
    for r in &cfg.rooms {
        let y = room_floor(cfg, r);
        lo = lo.min(Vec3::new(r.rect[0], y, r.rect[1]));
        hi = hi.max(Vec3::new(r.rect[2], y + cfg.room_height_m, r.rect[3]));
        top = top.max(y + cfg.room_height_m);
    }
    let grow = cfg.wall_m.max(cfg.mesh.shell_grow_m);
    let (lo, hi) = (lo - Vec3::splat(grow), hi + Vec3::splat(grow));
    let t = cfg.wall_m.max(cfg.mesh.shell_grow_m);
    let color = srgb(cfg.colors.shell);
    let mut b = Builder::new(vec![shell_part(cfg)]);
    let y0 = lo.y - cfg.slab_m;
    let y1 = top + cfg.slab_m;
    b.bx(
        Vec3::new(lo.x, y0, lo.z),
        Vec3::new(hi.x, lo.y, hi.z),
        color,
    );
    b.bx(
        Vec3::new(lo.x, y1, lo.z),
        Vec3::new(hi.x, y1 + cfg.slab_m, hi.z),
        color,
    );
    // Walls, with the street door in the entrance's outer wall (west side).
    let door = entrance_door(cfg);
    let (g0, g1) = (door.0, door.1);
    b.bx(
        Vec3::new(lo.x, y0, lo.z),
        Vec3::new(lo.x + t, y1, g0),
        color,
    );
    b.bx(
        Vec3::new(lo.x, y0, g1),
        Vec3::new(lo.x + t, y1, hi.z),
        color,
    );
    b.bx(
        Vec3::new(lo.x, y0 + cfg.door_height_m, g0),
        Vec3::new(lo.x + t, y1, g1),
        color,
    );
    b.bx(
        Vec3::new(hi.x - t, y0, lo.z),
        Vec3::new(hi.x, y1, hi.z),
        color,
    );
    b.bx(
        Vec3::new(lo.x, y0, lo.z),
        Vec3::new(hi.x, y1, lo.z + t),
        color,
    );
    b.bx(
        Vec3::new(lo.x, y0, hi.z - t),
        Vec3::new(hi.x, y1, hi.z),
        color,
    );
    b.finish()
}

/// The street door gap (z range) on the entrance's outer west wall.
fn entrance_door(cfg: &HospitalConfig) -> (f32, f32) {
    let r = cfg.room(&cfg.entrance);
    let (z0, z1) = r.map_or((0.0, 0.0), |r| (r.rect[1], r.rect[3]));
    let mid = (z0 + z1) * 0.5;
    let half = cfg.door_width_m * 0.5;
    (mid - half, mid + half)
}

fn is_lower_stair(cfg: &HospitalConfig, part: usize) -> bool {
    cfg.stairs
        .iter()
        .any(|s| part_index(cfg, &s.lower) == Some(part))
}

fn is_upper_stair(cfg: &HospitalConfig, part: usize) -> bool {
    cfg.stairs
        .iter()
        .any(|s| part_index(cfg, &s.upper) == Some(part))
}

/// The floor a room is on.
fn floor_of(cfg: &HospitalConfig, part: usize) -> i32 {
    cfg.rooms.get(part).map_or(0, |r| r.floor)
}

/// The overlap (along the edge axis) of two rooms sharing this wall, if they are on one floor.
fn edge_overlap(cfg: &HospitalConfig, a: usize, b: usize, edge: Edge) -> Option<(f32, f32)> {
    if a == b || floor_of(cfg, a) != floor_of(cfg, b) {
        return None;
    }
    let (ra, rb) = (&cfg.rooms[a], &cfg.rooms[b]);
    let near = 1e-3;
    let span = match edge {
        Edge::MinX if (rb.rect[2] - ra.rect[0]).abs() < near => {
            Some((ra.rect[1], ra.rect[3], rb.rect[1], rb.rect[3]))
        }
        Edge::MaxX if (rb.rect[0] - ra.rect[2]).abs() < near => {
            Some((ra.rect[1], ra.rect[3], rb.rect[1], rb.rect[3]))
        }
        Edge::MinZ if (rb.rect[3] - ra.rect[1]).abs() < near => {
            Some((ra.rect[0], ra.rect[2], rb.rect[0], rb.rect[2]))
        }
        Edge::MaxZ if (rb.rect[1] - ra.rect[3]).abs() < near => {
            Some((ra.rect[0], ra.rect[2], rb.rect[0], rb.rect[2]))
        }
        _ => None,
    }?;
    let (a0, a1, b0, b1) = span;
    let lo = a0.max(b0);
    let hi = a1.min(b1);
    (hi - lo > cfg.mesh.gap_m).then_some((lo, hi))
}

/// The doorway (along the edge axis) a door makes between two rooms on this wall.
fn door_gap(
    cfg: &HospitalConfig,
    a: usize,
    b: usize,
    edge: Edge,
    d: &DoorDef,
) -> Option<(f32, f32)> {
    let (lo, hi) = edge_overlap(cfg, a, b, edge)?;
    let mid = (lo + hi) * 0.5 + d.offset_m;
    let half = cfg.door_width_m * 0.5;
    let (g0, g1) = (mid - half, mid + half);
    let (g0, g1) = (g0.max(lo + cfg.mesh.gap_m), g1.min(hi - cfg.mesh.gap_m));
    (g1 - g0 > cfg.mesh.join_m).then_some((g0, g1))
}

/// Builds one wall of a room: solid where no room covers it, a doorway where one of its doors is.
fn walls_on_edge(cfg: &HospitalConfig, part: usize, edge: Edge, b: &mut Builder) {
    let r = &cfg.rooms[part];
    let fy = room_floor(cfg, r);
    let h = cfg.room_height_m;
    let t = cfg.wall_m;
    let (span0, span1) = match edge {
        Edge::MinX | Edge::MaxX => (r.rect[1], r.rect[3]),
        Edge::MinZ | Edge::MaxZ => (r.rect[0], r.rect[2]),
    };
    let fixed = match edge {
        Edge::MinX => r.rect[0],
        Edge::MaxX => r.rect[2],
        Edge::MinZ => r.rect[1],
        Edge::MaxZ => r.rect[3],
    };
    // The part of this edge another room already walls (lower index builds the shared wall).
    let mut covered: Vec<(f32, f32)> = Vec::new();
    // Doorways this room must cut itself (doors to a room that does not wall this edge).
    let mut gaps: Vec<(f32, f32)> = Vec::new();
    for (other, other_room) in cfg.rooms.iter().enumerate() {
        if other == part {
            continue;
        }
        let Some(ov) = edge_overlap(cfg, part, other, edge) else {
            continue;
        };
        if other < part {
            covered.push(ov);
            continue;
        }
        let Some(d) = cfg.doors.iter().find(|d| {
            (d.a == r.id && d.b == other_room.id) || (d.b == r.id && d.a == other_room.id)
        }) else {
            continue;
        };
        if let Some(g) = door_gap(cfg, part, other, edge, d) {
            gaps.push(g);
        }
    }
    // The street door of the entrance room, on its outer west wall.
    if r.id == cfg.entrance && edge == Edge::MinX {
        gaps.push(entrance_door(cfg));
    }
    let mut holes: Vec<(f32, f32, bool)> = covered.iter().map(|&(a, b)| (a, b, false)).collect();
    holes.extend(gaps.iter().map(|&(a, b)| (a, b, true)));
    holes.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut cursor = span0;
    let join = cfg.mesh.join_m;
    for (h0, h1, lintel) in holes {
        if h0 > cursor + join {
            wall_piece(cfg, edge, fixed, cursor, h0, fy, h, t, b);
        }
        if lintel {
            let h0 = h0.max(cursor);
            if h1 - h0 > join {
                lintel_piece(cfg, edge, fixed, h0, h1, fy, h, t, b);
            }
        }
        cursor = cursor.max(h1);
    }
    if cursor < span1 - join {
        wall_piece(cfg, edge, fixed, cursor, span1, fy, h, t, b);
    }
}

#[allow(clippy::too_many_arguments)]
fn wall_piece(
    cfg: &HospitalConfig,
    edge: Edge,
    fixed: f32,
    s0: f32,
    s1: f32,
    fy: f32,
    h: f32,
    t: f32,
    b: &mut Builder,
) {
    let color = srgb(cfg.colors.wall);
    let (min, max) = wall_box(edge, fixed, s0, s1, fy, fy + h, t);
    b.bx(min, max, color);
}

#[allow(clippy::too_many_arguments)]
fn lintel_piece(
    cfg: &HospitalConfig,
    edge: Edge,
    fixed: f32,
    s0: f32,
    s1: f32,
    fy: f32,
    h: f32,
    t: f32,
    b: &mut Builder,
) {
    let color = srgb(cfg.colors.wall);
    let (min, max) = wall_box(edge, fixed, s0, s1, fy + cfg.door_height_m, fy + h, t);
    b.bx(min, max, color);
}

/// The box of a wall piece on one edge, between `s0..s1` along the edge and `y0..y1` up. `fixed` is
/// the wall line (the room's own side).
fn wall_box(edge: Edge, fixed: f32, s0: f32, s1: f32, y0: f32, y1: f32, t: f32) -> (Vec3, Vec3) {
    match edge {
        Edge::MinX => (Vec3::new(fixed, y0, s0), Vec3::new(fixed + t, y1, s1)),
        Edge::MaxX => (Vec3::new(fixed - t, y0, s0), Vec3::new(fixed, y1, s1)),
        Edge::MinZ => (Vec3::new(s0, y0, fixed), Vec3::new(s1, y1, fixed + t)),
        Edge::MaxZ => (Vec3::new(s0, y0, fixed - t), Vec3::new(s1, y1, fixed)),
    }
}

/// Steps of a staircase from the room floor up to the next floor, plus the landing at the top so the
/// upper floor's door is reachable from the top step.
fn stairs(cfg: &HospitalConfig, r: &RoomDef, fy: f32, b: &mut Builder) {
    let rise0 = 0.25_f32.min(cfg.floor_height_m / 4.0);
    let steps = (cfg.floor_height_m / rise0).ceil().max(2.0) as usize;
    let rise = cfg.floor_height_m / steps as f32;
    let along_x = (r.rect[2] - r.rect[0]) >= (r.rect[3] - r.rect[1]);
    let (len0, len1) = if along_x {
        (r.rect[0], r.rect[2])
    } else {
        (r.rect[1], r.rect[3])
    };
    let (cross0, cross1) = if along_x {
        (r.rect[1], r.rect[3])
    } else {
        (r.rect[0], r.rect[2])
    };
    let tread = (len1 - len0) / steps as f32;
    let stair_w =
        ((cross1 - cross0) * 0.5).clamp(cfg.mesh.stair_width_m[0], cfg.mesh.stair_width_m[1]);
    let color = srgb(cfg.colors.stair);
    for i in 0..steps {
        let top = fy + rise * (i + 1) as f32;
        let s0 = len0 + tread * i as f32;
        let s1 = s0 + tread;
        let (min, max) = if along_x {
            (
                Vec3::new(s0, fy, cross0),
                Vec3::new(s1, top, cross0 + stair_w),
            )
        } else {
            (
                Vec3::new(cross0, fy, s0),
                Vec3::new(cross0 + stair_w, top, s1),
            )
        };
        b.bx(min, max, color);
    }
    // The landing at the upper floor covers the rest of the room, so the top step leads to the
    // upper floor's door.
    let top = fy + cfg.floor_height_m;
    let t = cfg.slab_m;
    if along_x {
        b.bx(
            Vec3::new(r.rect[0], top - t, cross0 + stair_w),
            Vec3::new(r.rect[2], top, cross1),
            color,
        );
    } else {
        b.bx(
            Vec3::new(cross0 + stair_w, top - t, r.rect[1]),
            Vec3::new(cross1, top, r.rect[2]),
            color,
        );
    }
}

/// Collects vertices and triangles of one block.
struct Builder {
    m: HospitalBlockMesh,
}

impl Builder {
    fn new(parts: Vec<usize>) -> Self {
        Self {
            m: HospitalBlockMesh {
                parts,
                ..Default::default()
            },
        }
    }

    fn finish(self) -> HospitalBlockMesh {
        self.m
    }

    /// One quad, added in both windings (so it is lit from either side).
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 3]) {
        let base = self.m.positions.len() as u32;
        for p in [a, b, c, d] {
            self.m.positions.push(p);
            self.m.colors.push(color);
            self.m.bounds.0 = self.m.bounds.0.min(p);
            self.m.bounds.1 = self.m.bounds.1.max(p);
        }
        self.m
            .indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        self.m
            .indices
            .extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }

    /// One box: six quads.
    fn bx(&mut self, min: Vec3, max: Vec3, color: [f32; 3]) {
        let (x0, y0, z0) = (min.x, min.y, min.z);
        let (x1, y1, z1) = (max.x, max.y, max.z);
        self.quad(
            Vec3::new(x0, y0, z0),
            Vec3::new(x1, y0, z0),
            Vec3::new(x1, y0, z1),
            Vec3::new(x0, y0, z1),
            color,
        );
        self.quad(
            Vec3::new(x0, y1, z0),
            Vec3::new(x0, y1, z1),
            Vec3::new(x1, y1, z1),
            Vec3::new(x1, y1, z0),
            color,
        );
        self.quad(
            Vec3::new(x0, y0, z0),
            Vec3::new(x0, y1, z0),
            Vec3::new(x1, y1, z0),
            Vec3::new(x1, y0, z0),
            color,
        );
        self.quad(
            Vec3::new(x0, y0, z1),
            Vec3::new(x1, y0, z1),
            Vec3::new(x1, y1, z1),
            Vec3::new(x0, y1, z1),
            color,
        );
        self.quad(
            Vec3::new(x0, y0, z0),
            Vec3::new(x0, y0, z1),
            Vec3::new(x0, y1, z1),
            Vec3::new(x0, y1, z0),
            color,
        );
        self.quad(
            Vec3::new(x1, y0, z0),
            Vec3::new(x1, y1, z0),
            Vec3::new(x1, y1, z1),
            Vec3::new(x1, y0, z1),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_room_has_a_mesh_and_a_part() {
        let cfg = HospitalConfig::load().expect("data/hospital.json");
        let blocks = build_blocks(&cfg);
        assert_eq!(
            blocks.len(),
            cfg.rooms.len() + 1,
            "one block per room plus the shell"
        );
        for (i, b) in blocks.iter().enumerate() {
            assert!(!b.positions.is_empty(), "block {i} is empty");
            assert!(!b.indices.is_empty(), "block {i} has no triangles");
            assert!(!b.parts.is_empty(), "block {i} touches no part");
            assert!(b.bounds.1.x > b.bounds.0.x, "block {i} has a box");
        }
        assert_eq!(blocks.last().expect("shell").parts, vec![shell_part(&cfg)]);
    }

    #[test]
    fn the_entrance_wall_has_a_street_door() {
        let cfg = HospitalConfig::load().expect("data/hospital.json");
        let (g0, g1) = entrance_door(&cfg);
        assert!(g1 > g0);
        let r = cfg.room(&cfg.entrance).expect("entrance");
        assert!(
            g0 >= r.rect[1] && g1 <= r.rect[3],
            "the door is inside the entrance wall"
        );
    }
}
