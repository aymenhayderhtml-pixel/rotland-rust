//! The bunker's concrete geometry: one mesh per space (floor, ceiling, walls with doorways and
//! stairs). Pure box arithmetic, no GPU: the runtime uploads these meshes.

use glam::Vec3;

use super::config::{BunkerColors, BunkerConfig};
use super::layout::{BunkerLayout, SpaceKind};

/// How close two coordinates must be to count as touching (metres).
const EPS: f32 = 1e-3;

/// One space's mesh: triangles facing the air, vertex colours and the part it belongs to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BunkerBlockMesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub colors: Vec<[u8; 4]>,
    pub bounds: (Vec3, Vec3),
    pub parts: Vec<usize>,
}

/// A plain triangle list being built.
#[derive(Default)]
struct MeshBuilder {
    positions: Vec<Vec3>,
    indices: Vec<u32>,
    colors: Vec<[u8; 4]>,
}

impl MeshBuilder {
    /// Adds a quad (four corners in order, counter-clockwise seen from its front).
    fn quad(&mut self, corners: [Vec3; 4], color: [u8; 4]) {
        let base = self.positions.len() as u32;
        self.positions.extend(corners);
        self.colors.extend([color; 4]);
        self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

fn rgba(rgb: [u8; 3]) -> [u8; 4] {
    [rgb[0], rgb[1], rgb[2], u8::MAX]
}

fn wall_color(colors: &BunkerColors, kind: SpaceKind) -> [u8; 4] {
    rgba(match kind {
        SpaceKind::Room => colors.room,
        SpaceKind::Corridor => colors.corridor,
        SpaceKind::Stairs => colors.stair,
        SpaceKind::Hatch => colors.hatch,
    })
}

/// One vertical wall face of a space: its axis (0 = x, 1 = z), its plane coordinate, the span along
/// the other horizontal axis and the vertical span.
#[derive(Clone, Copy)]
struct Side {
    axis: usize,
    plane: f32,
    u_min: f32,
    u_max: f32,
    y_min: f32,
    y_max: f32,
    facing_positive: bool,
}

impl Side {
    /// Adds a wall quad between u0..u1 and y0..y1, facing out of the space.
    fn quad(&self, b: &mut MeshBuilder, u0: f32, u1: f32, y0: f32, y1: f32, color: [u8; 4]) {
        if u1 - u0 <= EPS || y1 - y0 <= EPS {
            return;
        }
        let corners = if self.axis == 0 {
            let x = self.plane;
            if self.facing_positive {
                [Vec3::new(x, y0, u1), Vec3::new(x, y0, u0), Vec3::new(x, y1, u0), Vec3::new(x, y1, u1)]
            } else {
                [Vec3::new(x, y0, u0), Vec3::new(x, y0, u1), Vec3::new(x, y1, u1), Vec3::new(x, y1, u0)]
            }
        } else {
            let z = self.plane;
            if self.facing_positive {
                [Vec3::new(u0, y0, z), Vec3::new(u1, y0, z), Vec3::new(u1, y1, z), Vec3::new(u0, y1, z)]
            } else {
                [Vec3::new(u1, y0, z), Vec3::new(u0, y0, z), Vec3::new(u0, y1, z), Vec3::new(u1, y1, z)]
            }
        };
        // Walls are seen from both sides (a room's inside and the corridor's): both windings.
        b.quad(corners, color);
        b.quad([corners[0], corners[3], corners[2], corners[1]], color);
    }
}

/// One link seen from one side of a wall: where it cuts the side and how the wall is shared.
#[derive(Clone, Copy)]
struct Cut {
    u0: f32,
    u1: f32,
    /// The other space's vertical span (for the side that does not own the doorway).
    other_min_y: f32,
    other_max_y: f32,
    /// This side builds the doorway (the wall around it); the other side builds nothing inside
    /// the shared vertical span.
    owner: bool,
    door_y0: f32,
    door_y1: f32,
}

/// Segments (y0, y1) of a wall to build in one u interval.
fn wall_segments(cut: Option<&Cut>, side: &Side) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    match cut {
        None => out.push((side.y_min, side.y_max)),
        Some(c) if c.owner => {
            if c.door_y0 > side.y_min + EPS {
                out.push((side.y_min, c.door_y0));
            }
            if c.door_y1 < side.y_max - EPS {
                out.push((c.door_y1, side.y_max));
            }
        }
        Some(c) => {
            if c.other_min_y > side.y_min + EPS {
                out.push((side.y_min, c.other_min_y));
            }
            if c.other_max_y < side.y_max - EPS {
                out.push((c.other_max_y, side.y_max));
            }
        }
    }
    // Merge overlapping or touching segments (two links can cover one interval).
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = Vec::new();
    for (y0, y1) in out {
        match merged.last_mut() {
            Some(last) if y0 <= last.1 + EPS => last.1 = last.1.max(y1),
            _ => merged.push((y0, y1)),
        }
    }
    merged
}

/// Builds one space's mesh.
pub fn build_space(cfg: &BunkerConfig, layout: &BunkerLayout, part: usize) -> BunkerBlockMesh {
    let Some(space) = layout.spaces().get(part) else {
        return BunkerBlockMesh::default();
    };
    let mut b = MeshBuilder::default();
    let color = wall_color(&cfg.colors, space.kind);
    floor_and_ceiling(cfg, space.min, space.max, space.kind, &mut b);
    for axis in 0..2 {
        for high in [false, true] {
            let open = cfg.spaces[part].open_sides.iter().any(|s| {
                s.trim().to_ascii_lowercase()
                    == match (axis, high) {
                        (0, false) => "minx",
                        (0, true) => "maxx",
                        (_, false) => "minz",
                        (_, true) => "maxz",
                    }
            });
            if open {
                continue;
            }
            let side = side_of(space.min, space.max, axis, high);
            let cuts = cuts_for(cfg, layout, part, &side);
            build_side(&side, &cuts, color, &mut b);
        }
    }
    if space.kind == SpaceKind::Stairs {
        build_stairs(cfg, layout, part, &mut b);
    }
    BunkerBlockMesh {
        positions: b.positions,
        indices: b.indices,
        colors: b.colors,
        bounds: (space.min, space.max),
        parts: vec![part],
    }
}

/// Floor (up) and ceiling (down) quads of a box. The hatch has no floor: it stands on the ground.
fn floor_and_ceiling(cfg: &BunkerConfig, min: Vec3, max: Vec3, kind: SpaceKind, b: &mut MeshBuilder) {
    if kind != SpaceKind::Hatch {
        b.quad(
            [
                Vec3::new(min.x, min.y, min.z),
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(max.x, min.y, max.z),
                Vec3::new(max.x, min.y, min.z),
            ],
            rgba(cfg.colors.floor),
        );
    }
    b.quad(
        [
            Vec3::new(min.x, max.y, min.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::new(min.x, max.y, max.z),
        ],
        rgba(cfg.colors.ceiling),
    );
}

/// The face of a box on one side: axis 0 = x face, axis 1 = z face; `high` = the max side.
fn side_of(min: Vec3, max: Vec3, axis: usize, high: bool) -> Side {
    match axis {
        0 => Side {
            axis,
            plane: if high { max.x } else { min.x },
            u_min: min.z,
            u_max: max.z,
            y_min: min.y,
            y_max: max.y,
            facing_positive: high,
        },
        _ => Side {
            axis,
            plane: if high { max.z } else { min.z },
            u_min: min.x,
            u_max: max.x,
            y_min: min.y,
            y_max: max.y,
            facing_positive: high,
        },
    }
}

/// The cuts one link makes on this side, if the two spaces share this face.
fn cuts_for(cfg: &BunkerConfig, layout: &BunkerLayout, part: usize, side: &Side) -> Vec<Cut> {
    let Some(space) = layout.spaces().get(part) else {
        return Vec::new();
    };
    let mut cuts = Vec::new();
    for &other in layout.neighbours(part) {
        let n = &layout.spaces()[other];
        let (n_lo, n_hi) = if side.axis == 0 { (n.min.x, n.max.x) } else { (n.min.z, n.max.z) };
        let touches = if side.facing_positive {
            (n_lo - side.plane).abs() <= EPS
        } else {
            (n_hi - side.plane).abs() <= EPS
        };
        if !touches {
            continue;
        }
        let (n_u0, n_u1) = if side.axis == 0 { (n.min.z, n.max.z) } else { (n.min.x, n.max.x) };
        let (u0, u1) = (side.u_min.max(n_u0), side.u_max.min(n_u1));
        let (oy0, oy1) = (space.min.y.max(n.min.y), space.max.y.min(n.max.y));
        if u1 - u0 <= EPS || oy1 - oy0 <= EPS {
            continue;
        }
        let owner = part < other;
        let door_y0 = oy0;
        let door_y1 = (oy0 + cfg.door_height_m).min(oy1);
        let half = cfg.door_width_m.min(u1 - u0) * 0.5;
        let centre = (u0 + u1) * 0.5;
        cuts.push(Cut {
            u0: if owner { centre - half } else { u0 },
            u1: if owner { centre + half } else { u1 },
            other_min_y: n.min.y,
            other_max_y: n.max.y,
            owner,
            door_y0,
            door_y1,
        });
    }
    cuts
}

/// Builds one side: full wall between the cuts, the doorway frame on the owning side and the rest
/// of its own vertical span on the other side.
fn build_side(side: &Side, cuts: &[Cut], color: [u8; 4], b: &mut MeshBuilder) {
    let mut edges = vec![side.u_min, side.u_max];
    for c in cuts {
        edges.push(c.u0.clamp(side.u_min, side.u_max));
        edges.push(c.u1.clamp(side.u_min, side.u_max));
    }
    edges.sort_by(|a, b| a.total_cmp(b));
    edges.dedup_by(|a, b| (*a - *b).abs() <= EPS);
    for w in edges.windows(2) {
        let (u0, u1) = (w[0], w[1]);
        if u1 - u0 <= EPS {
            continue;
        }
        let mid = (u0 + u1) * 0.5;
        let cover = cuts.iter().find(|c| c.u0 <= mid && mid <= c.u1);
        for (y0, y1) in wall_segments(cover, side) {
            side.quad(b, u0, u1, y0, y1, color);
        }
    }
}

/// The smallest floor change a stairwell must span to build a flight (metres).
const MIN_FLOOR_CHANGE: f32 = 0.2; // new: DECISIONS 2026-12-10 (stairs only between real floors)

/// The stair flight inside a stairwell: steps between the two spaces it joins, from the higher
/// floor down to the lower one. The flight runs along the stairwell's longer horizontal axis.
fn build_stairs(cfg: &BunkerConfig, layout: &BunkerLayout, part: usize, b: &mut MeshBuilder) {
    let Some(space) = layout.spaces().get(part) else {
        return;
    };
    let nbrs = layout.neighbours(part);
    let (Some(&a), Some(&other)) = (nbrs.first(), nbrs.get(1)) else {
        return;
    };
    let (sa, sb) = (&layout.spaces()[a], &layout.spaces()[other]);
    let (hi, lo) = if sa.floor_y() >= sb.floor_y() { (sa, sb) } else { (sb, sa) };
    let (y0, y1) = (hi.floor_y(), lo.floor_y());
    if y0 - y1 < MIN_FLOOR_CHANGE {
        return;
    }
    let size = space.size();
    let axis = if size.z > size.x { 1 } else { 0 }; // long axis: 0 = x, 1 = z
    let (u_min, u_max) = if axis == 0 { (space.min.x, space.max.x) } else { (space.min.z, space.max.z) };
    let hi_centre = hi.centre();
    let start_at_max = if axis == 0 { hi_centre.x > space.centre().x } else { hi_centre.z > space.centre().z };
    let (u_start, u_end) = if start_at_max { (u_max, u_min) } else { (u_min, u_max) };
    let (w0, w1) = if axis == 0 { (space.min.z, space.max.z) } else { (space.min.x, space.max.x) };
    let steps = (((y0 - y1) / cfg.stair_rise_m).ceil() as usize).max(1);
    let rise = (y0 - y1) / steps as f32;
    let run = (u_end - u_start) / steps as f32;
    let color = wall_color(&cfg.colors, SpaceKind::Stairs);
    let facing_positive = u_end > u_start;
    for i in 0..steps {
        let ua = u_start + run * i as f32;
        let ub = ua + run;
        let top = y0 - rise * (i + 1) as f32;
        // Tread, facing up.
        let tread = if axis == 0 {
            [Vec3::new(ua, top, w0), Vec3::new(ua, top, w1), Vec3::new(ub, top, w1), Vec3::new(ub, top, w0)]
        } else {
            [Vec3::new(w0, top, ua), Vec3::new(w0, top, ub), Vec3::new(w1, top, ub), Vec3::new(w1, top, ua)]
        };
        b.quad(tread, color);
        // Riser under the next tread's edge, facing the way down.
        let riser = Side {
            axis,
            plane: ub,
            u_min: w0,
            u_max: w1,
            y_min: top,
            y_max: top + rise,
            facing_positive,
        };
        riser.quad(b, w0, w1, top, top + rise, color);
    }
}
