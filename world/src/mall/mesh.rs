//! Mall box geometry (V10 W6 W4D): floors, ceilings and walls of every room as one mesh block per
//! room, plus one exterior shell block. Pure: the runtime moves the mesh to world metres.
//!
//! Walls sit just inside a room's rect. A wall shared by two rooms is built once (by the lower room
//! index) with a doorway at each door; the other room only builds the part of its edge nobody else
//! covers. The atrium's top ceiling is cut open in the middle: the broken skylight.

use glam::Vec3;

use super::config::{DoorDef, MallConfig, RoomDef};
use super::layout::{part_index, room_floor, shell_part};

/// One mesh block: indexed triangles, one colour per vertex, a box and the parts it touches.
#[derive(Clone, Debug)]
pub struct MallBlockMesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub colors: Vec<[f32; 3]>,
    pub bounds: (Vec3, Vec3),
    pub parts: Vec<usize>,
}

impl Default for MallBlockMesh {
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
const BYTE_MAX: f32 = 255.0; // data: mall.json colors

fn srgb(c: [u8; 3]) -> [f32; 3] {
    [
        c[0] as f32 / BYTE_MAX,
        c[1] as f32 / BYTE_MAX,
        c[2] as f32 / BYTE_MAX,
    ]
}

/// Builds one block per room (in data order) plus the exterior shell block last.
pub fn build_blocks(cfg: &MallConfig) -> Vec<MallBlockMesh> {
    let mut out: Vec<MallBlockMesh> = (0..cfg.rooms.len()).map(|i| room_mesh(cfg, i)).collect();
    out.push(shell_mesh(cfg));
    out
}

/// The mesh of one room: floor and ceiling slabs, four walls with doorways, and the escalator when
/// it is the lower room of a flight.
fn room_mesh(cfg: &MallConfig, part: usize) -> MallBlockMesh {
    let r = &cfg.rooms[part];
    let fy = room_floor(cfg, r);
    let h = cfg.room_height_m;
    let t = cfg.slab_m;
    let mut b = Builder::new(vec![part]);
    if !is_upper_escalator(cfg, part) {
        // The balcony room's floor is a ring around the open middle, with a railing on its edge.
        let hole = if r.id == cfg.balcony.room { cfg.balcony.hole } else { 0.0 };
        slab_with_hole(r, fy - t, t, hole, srgb(cfg.colors.floor), &mut b);
        if hole > 0.0 {
            railing(cfg, r, fy, &mut b);
        }
    }
    if !is_lower_escalator(cfg, part) {
        ceiling(cfg, part, fy + h, t, &mut b);
    }
    for edge in EDGES {
        walls_on_edge(cfg, part, edge, &mut b);
    }
    if is_lower_escalator(cfg, part) {
        escalator(cfg, r, fy, &mut b);
    }
    b.finish()
}

/// The ceiling slab of a room, or four slabs around a middle hole when it is the skylight room.
fn ceiling(cfg: &MallConfig, part: usize, y: f32, t: f32, b: &mut Builder) {
    let r = &cfg.rooms[part];
    let hole = if r.id == cfg.skylight.room {
        cfg.skylight.hole
    } else if r.id == cfg.balcony.open_room {
        cfg.balcony.hole
    } else {
        0.0
    };
    slab_with_hole(r, y, t, hole, srgb(cfg.colors.ceiling), b);
}

/// A slab over the room with its middle `hole` share left open (0 = a full slab).
fn slab_with_hole(r: &RoomDef, y: f32, t: f32, hole: f32, color: [f32; 3], b: &mut Builder) {
    if hole <= 0.0 {
        b.bx(
            Vec3::new(r.rect[0], y, r.rect[1]),
            Vec3::new(r.rect[2], y + t, r.rect[3]),
            color,
        );
        return;
    }
    let [x0, z0, x1, z1] = r.open_rect(hole);
    b.bx(Vec3::new(r.rect[0], y, r.rect[1]), Vec3::new(x0, y + t, r.rect[3]), color);
    b.bx(Vec3::new(x1, y, r.rect[1]), Vec3::new(r.rect[2], y + t, r.rect[3]), color);
    b.bx(Vec3::new(x0, y, r.rect[1]), Vec3::new(x1, y + t, z0), color);
    b.bx(Vec3::new(x0, y, z1), Vec3::new(x1, y + t, r.rect[3]), color);
}

/// Railing along the four edges of the open middle of a balcony floor (floor top at `fy`).
fn railing(cfg: &MallConfig, r: &RoomDef, fy: f32, b: &mut Builder) {
    let [x0, z0, x1, z1] = r.open_rect(cfg.balcony.hole);
    let (rail, th) = (cfg.balcony.rail_m, cfg.balcony.rail_thick_m);
    let color = srgb(cfg.colors.stair);
    let top = fy + rail;
    b.bx(Vec3::new(x0, fy, z0 - th), Vec3::new(x1, top, z0), color);
    b.bx(Vec3::new(x0, fy, z1), Vec3::new(x1, top, z1 + th), color);
    b.bx(Vec3::new(x0 - th, fy, z0), Vec3::new(x0, top, z1), color);
    b.bx(Vec3::new(x1, fy, z0), Vec3::new(x1 + th, top, z1), color);
}

/// The exterior shell around the whole building: four walls, a floor and a roof, with the street
/// door cut in the entrance's outer wall. It is its own part, so it is drawn from outside only.
fn shell_mesh(cfg: &MallConfig) -> MallBlockMesh {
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
    b.bx(Vec3::new(lo.x, y0, lo.z), Vec3::new(hi.x, lo.y, hi.z), color);
    b.bx(
        Vec3::new(lo.x, y1, lo.z),
        Vec3::new(hi.x, y1 + cfg.slab_m, hi.z),
        color,
    );
    // Walls, with the street door in the entrance's outer wall (west side).
    let door = entrance_door(cfg);
    let (g0, g1) = (door.0, door.1);
    b.bx(Vec3::new(lo.x, y0, lo.z), Vec3::new(lo.x + t, y1, g0), color);
    b.bx(Vec3::new(lo.x, y0, g1), Vec3::new(lo.x + t, y1, hi.z), color);
    b.bx(
        Vec3::new(lo.x, y0 + cfg.door_height_m, g0),
        Vec3::new(lo.x + t, y1, g1),
        color,
    );
    b.bx(Vec3::new(hi.x - t, y0, lo.z), Vec3::new(hi.x, y1, hi.z), color);
    b.bx(Vec3::new(lo.x, y0, lo.z), Vec3::new(hi.x, y1, lo.z + t), color);
    b.bx(Vec3::new(lo.x, y0, hi.z - t), Vec3::new(hi.x, y1, hi.z), color);
    b.finish()
}

/// The street door gap (z range) on the entrance's outer west wall.
fn entrance_door(cfg: &MallConfig) -> (f32, f32) {
    let r = cfg.room(&cfg.entrance);
    let (z0, z1) = r.map_or((0.0, 0.0), |r| (r.rect[1], r.rect[3]));
    let mid = (z0 + z1) * 0.5;
    let half = cfg.door_width_m * 0.5;
    (mid - half, mid + half)
}

fn is_lower_escalator(cfg: &MallConfig, part: usize) -> bool {
    cfg.escalators
        .iter()
        .any(|s| part_index(cfg, &s.lower) == Some(part))
}

fn is_upper_escalator(cfg: &MallConfig, part: usize) -> bool {
    cfg.escalators
        .iter()
        .any(|s| part_index(cfg, &s.upper) == Some(part))
}

/// The floor a room is on.
fn floor_of(cfg: &MallConfig, part: usize) -> i32 {
    cfg.rooms.get(part).map_or(0, |r| r.floor)
}

/// The overlap (along the edge axis) of two rooms sharing this wall, if they are on one floor.
fn edge_overlap(cfg: &MallConfig, a: usize, b: usize, edge: Edge) -> Option<(f32, f32)> {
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
    cfg: &MallConfig,
    a: usize,
    b: usize,
    edge: Edge,
    d: &DoorDef,
) -> Option<(f32, f32)> {
    let (lo, hi) = edge_overlap(cfg, a, b, edge)?;
    let mid = (lo + hi) * 0.5 + d.offset_m;
    let half = door_width(cfg, a, b) * 0.5;
    let (g0, g1) = (mid - half, mid + half);
    let (g0, g1) = (g0.max(lo + cfg.mesh.gap_m), g1.min(hi - cfg.mesh.gap_m));
    (g1 - g0 > cfg.mesh.join_m).then_some((g0, g1))
}

/// The doorway width between two rooms: a shop front has the wide opening.
fn door_width(cfg: &MallConfig, a: usize, b: usize) -> f32 {
    let shop = |p: usize| cfg.shop_fronts.contains_key(&cfg.rooms[p].kind);
    if shop(a) || shop(b) { cfg.shop_door_width_m } else { cfg.door_width_m }
}

/// A shop front on one edge: the span it covers and its colour.
type Front = (f32, f32, [f32; 3]);

/// The shop fronts of the other rooms that share this edge.
fn fronts_on_edge(cfg: &MallConfig, part: usize, edge: Edge) -> Vec<Front> {
    cfg.rooms
        .iter()
        .enumerate()
        .filter_map(|(o, room)| {
            if o == part {
                return None;
            }
            let col = *cfg.shop_fronts.get(&room.kind)?;
            let (lo, hi) = edge_overlap(cfg, part, o, edge)?;
            Some((lo, hi, srgb(col)))
        })
        .collect()
}

/// The shop front colour at `s`, if a shop front covers it.
fn front_at(fronts: &[Front], s: f32) -> Option<[f32; 3]> {
    fronts.iter().find(|f| s >= f.0 && s <= f.1).map(|f| f.2)
}

/// A solid run of wall from `s0` to `s1`, cut where a shop front starts or ends (the front colour
/// on the shop part, the wall colour elsewhere).
#[allow(clippy::too_many_arguments)]
fn wall_run(
    cfg: &MallConfig,
    edge: Edge,
    fixed: f32,
    (s0, s1): (f32, f32),
    fy: f32,
    h: f32,
    t: f32,
    fronts: &[Front],
    b: &mut Builder,
) {
    let wall = srgb(cfg.colors.wall);
    let mut cuts = vec![s0, s1];
    for f in fronts {
        cuts.extend([f.0, f.1].into_iter().filter(|c| *c > s0 && *c < s1));
    }
    cuts.sort_by(f32::total_cmp);
    for w in cuts.windows(2) {
        if w[1] - w[0] <= cfg.mesh.join_m {
            continue;
        }
        let col = front_at(fronts, (w[0] + w[1]) * 0.5).unwrap_or(wall);
        wall_piece(edge, fixed, w[0], w[1], fy, h, t, col, b);
    }
}

/// Builds one wall of a room: solid where no room covers it, a doorway where one of its doors is.
fn walls_on_edge(cfg: &MallConfig, part: usize, edge: Edge, b: &mut Builder) {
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

    let fronts = fronts_on_edge(cfg, part, edge);
    let mut cursor = span0;
    let join = cfg.mesh.join_m;
    for (h0, h1, lintel) in holes {
        if h0 > cursor + join {
            wall_run(cfg, edge, fixed, (cursor, h0), fy, h, t, &fronts, b);
        }
        if lintel {
            let h0 = h0.max(cursor);
            if h1 - h0 > join {
                // The sign strip over a shop door takes the shop's colour.
                let col = front_at(&fronts, (h0 + h1) * 0.5).unwrap_or(srgb(cfg.colors.wall));
                lintel_piece(cfg, edge, fixed, h0, h1, fy, h, t, col, b);
            }
        }
        cursor = cursor.max(h1);
    }
    if cursor < span1 - join {
        wall_run(cfg, edge, fixed, (cursor, span1), fy, h, t, &fronts, b);
    }
}

#[allow(clippy::too_many_arguments)]
fn wall_piece(
    edge: Edge,
    fixed: f32,
    s0: f32,
    s1: f32,
    fy: f32,
    h: f32,
    t: f32,
    color: [f32; 3],
    b: &mut Builder,
) {
    let (min, max) = wall_box(edge, fixed, s0, s1, fy, fy + h, t);
    b.bx(min, max, color);
}

#[allow(clippy::too_many_arguments)]
fn lintel_piece(
    cfg: &MallConfig,
    edge: Edge,
    fixed: f32,
    s0: f32,
    s1: f32,
    fy: f32,
    h: f32,
    t: f32,
    color: [f32; 3],
    b: &mut Builder,
) {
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

/// Steps of an escalator from the room floor up to the next floor, plus the landing at the top so
/// the upper floor's door is reachable from the top step.
fn escalator(cfg: &MallConfig, r: &RoomDef, fy: f32, b: &mut Builder) {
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
    m: MallBlockMesh,
}

impl Builder {
    fn new(parts: Vec<usize>) -> Self {
        Self {
            m: MallBlockMesh {
                parts,
                ..Default::default()
            },
        }
    }

    fn finish(self) -> MallBlockMesh {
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
