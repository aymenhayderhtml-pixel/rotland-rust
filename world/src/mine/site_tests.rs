//! Tests for the mine's world site: placement, pad, ground cuts and surface trimming (MINE-2A).

use glam::{IVec2, IVec3, Vec2, Vec3};

use super::site::{cover_margins, pad_height, MineSite};
use super::{blocks_near_mine, build_block, cell_is_cut, trim_above_ground, CarvedShape, Ground, MineConfig};
use crate::biome::BiomeId;
use crate::generator::WorldGenerator;

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world loads")
}

fn placed(w: &WorldGenerator) -> (&MineConfig, MineSite) {
    let p = w.mine_placement().expect("the mine is placed");
    (&p.cfg, p.site)
}

#[test]
fn local_frame_turns_with_yaw_and_round_trips() {
    let site = MineSite { origin: Vec3::new(5.0, 2.0, -3.0), yaw: 0.0 };
    // yaw 0: local +X is forward = (-sin 0, -cos 0) = -Z.
    let out = site.to_world(Vec3::new(1.0, 0.0, 0.0));
    assert!((out - Vec3::new(5.0, 2.0, -4.0)).length() < 1e-5, "got {out:?}");
    let turned = MineSite { origin: Vec3::ZERO, yaw: -std::f32::consts::FRAC_PI_2 };
    let east = turned.to_world(Vec3::new(1.0, 0.0, 0.0));
    assert!((east - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5, "yaw -PI/2 faces east, got {east:?}");
    for yaw in [0.0, 0.7, -2.1, 3.0] {
        let s = MineSite { origin: Vec3::new(10.0, 1.0, -4.0), yaw };
        let p = Vec3::new(3.0, -6.0, 8.5);
        assert!((s.to_local(s.to_world(p)) - p).length() < 1e-4);
    }
}

#[test]
fn pad_is_flat_inside_and_blends_back_outside() {
    let cfg = MineConfig::load().expect("mine.json");
    let half = cfg.site.pad_half_m[0];
    let blend = cfg.site.pad_blend_m;
    // Centre of the pad, and the far edge of the pad (inside): both give the mouth height.
    assert_eq!(pad_height(10.0, half, 0.0, 0.0, &cfg), 0.0);
    assert_eq!(pad_height(10.0, 2.0 * half - 0.5, 0.0, 0.0, &cfg), 0.0);
    // Halfway through the blend band: between the two.
    let mid = pad_height(10.0, 2.0 * half + blend * 0.5, 0.0, 0.0, &cfg);
    assert!(mid > 0.0 && mid < 10.0, "blend gave {mid}");
    // Past the band: untouched.
    assert_eq!(pad_height(10.0, 2.0 * half + blend + 1.0, 0.0, 0.0, &cfg), 10.0);
}

#[test]
fn same_seed_gives_the_same_site() {
    let (a, b) = (world(), world());
    assert_eq!(a.mine_site(), b.mine_site());
}

#[test]
fn site_sits_in_the_mountains_at_the_ground_height() {
    let w = world();
    let (_, site) = placed(&w);
    assert_eq!(w.biome(site.origin.x, site.origin.z), BiomeId::Mountains);
    assert!((w.height(site.origin.x, site.origin.z) - site.origin.y).abs() <= 0.05);
}

#[test]
fn pad_centre_is_at_the_mouth_height() {
    let w = world();
    let (cfg, site) = placed(&w);
    let c = site.to_world(Vec3::new(cfg.site.pad_half_m[0], 0.0, 0.0));
    assert!((w.height(c.x, c.z) - site.origin.y).abs() <= 0.05);
}

#[test]
fn every_block_far_from_the_mouth_is_covered() {
    let w = world();
    let (cfg, site) = placed(&w);
    let shape = CarvedShape::new(cfg, w.seed());
    let blocks = blocks_near_mine(cfg);
    let natural = |x: f32, z: f32| w.height_unpadded(x, z);
    let mut worst = f32::MAX;
    cover_margins(cfg, &shape, &blocks, &site, &natural, |_, margin| {
        worst = worst.min(margin);
        true
    });
    assert!(worst >= cfg.site.min_cover_m, "worst cover margin {worst}");
}

#[test]
fn ground_is_cut_at_the_mouth_and_not_far_away() {
    let w = world();
    let (cfg, site) = placed(&w);
    let (lo, hi) = site.world_xz_bounds(cfg);
    let m = cfg.site.hole_margin_m;
    let c0 = IVec2::new((site.origin.x / 64.0).floor() as i32, (site.origin.z / 64.0).floor() as i32);
    let mut cut_near_mouth = false;
    for dz in -3..=3 {
        for dx in -3..=3 {
            let coord = c0 + IVec2::new(dx, dz);
            let Some(mask) = w.mine_cut_cells(coord) else {
                continue;
            };
            for (k, &cut) in mask.iter().enumerate() {
                if !cut {
                    continue;
                }
                let (i, j) = ((k % 32) as f32, (k / 32) as f32);
                let p = Vec2::new(coord.x as f32 * 64.0 + (i + 0.5) * 2.0, coord.y as f32 * 64.0 + (j + 0.5) * 2.0);
                assert!(
                    p.x >= lo.x - m && p.x <= hi.x + m && p.y >= lo.y - m && p.y <= hi.y + m,
                    "cut at {p:?} is outside the mine"
                );
                if p.distance(Vec2::new(site.origin.x, site.origin.z)) < 10.0 {
                    cut_near_mouth = true;
                }
            }
        }
    }
    assert!(cut_near_mouth, "no ground cell is cut at the mouth");
}

/// Mine-local box around the mouth that the mouth tests look at (the pad, the mouth, the adit).
const WIN_MIN: Vec3 = Vec3::new(-24.0, -2.0, -8.0);
const WIN_MAX: Vec3 = Vec3::new(14.0, 6.0, 8.0);

/// Blocks whose box overlaps the mouth window.
fn window_blocks(cfg: &MineConfig) -> Vec<IVec3> {
    blocks_near_mine(cfg)
        .into_iter()
        .filter(|b| {
            let min = b.as_vec3() * cfg.block_m;
            let max = min + Vec3::splat(cfg.block_m);
            (0..3).all(|k| min[k] <= WIN_MAX[k] && max[k] >= WIN_MIN[k])
        })
        .collect()
}

/// Cave triangles (world metres) of the window's blocks, after the keep rule.
fn kept_cave(cfg: &MineConfig, seed: i32, g: &Ground) -> Vec<[Vec3; 3]> {
    let mut out = Vec::new();
    for block in window_blocks(cfg) {
        let mut m = build_block(cfg, seed, g, block, cfg.voxel_m);
        trim_above_ground(&mut m, cfg, seed, g);
        for t in m.indices.as_chunks::<3>().0 {
            out.push([t[0], t[1], t[2]].map(|i| g.site.to_world(m.positions[i as usize])));
        }
    }
    out
}

/// Ground triangles (world metres) of the uncut ground cells around the mouth window.
fn ground_tris(g: &Ground, shape: &CarvedShape) -> Vec<[Vec3; 3]> {
    let corners: Vec<Vec3> = (0..8)
        .map(|i| {
            let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
            g.site.to_world(Vec3::new(pick(1, WIN_MIN.x, WIN_MAX.x), 0.0, pick(4, WIN_MIN.z, WIN_MAX.z)))
        })
        .collect();
    let s = g.cell_m;
    let lo = corners.iter().fold(Vec2::splat(f32::MAX), |a, c| a.min(Vec2::new(c.x, c.z)));
    let hi = corners.iter().fold(Vec2::splat(f32::MIN), |a, c| a.max(Vec2::new(c.x, c.z)));
    let h = |x: f32, z: f32| Vec3::new(x, (g.height)(x, z), z);
    let mut out = Vec::new();
    for j in (lo.y / s).floor() as i32..(hi.y / s).ceil() as i32 {
        for i in (lo.x / s).floor() as i32..(hi.x / s).ceil() as i32 {
            let min = Vec2::new(i as f32, j as f32) * s;
            if cell_is_cut(shape, g, min) {
                continue;
            }
            let (a, b) = (h(min.x, min.y), h(min.x + s, min.y));
            let (c, d) = (h(min.x, min.y + s), h(min.x + s, min.y + s));
            out.push([a, c, b]);
            out.push([b, c, d]);
        }
    }
    out
}

/// Moller-Trumbore ray against one triangle: distance along the ray, if it hits in front.
fn ray_tri(o: Vec3, d: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - t[0];
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let k = e2.dot(q) * inv;
    (k > 1e-4).then_some(k)
}

/// Nearest hit within `max_t` metres of the ray start (unit direction `d`).
fn ray_hit(tris: &[[Vec3; 3]], o: Vec3, d: Vec3, max_t: f32) -> Option<f32> {
    tris.iter().filter_map(|t| ray_tri(o, d, t)).filter(|&k| k <= max_t).reduce(f32::min)
}

#[test]
fn path_from_the_pad_into_the_adit_is_open() {
    let w = world();
    let (cfg, site) = placed(&w);
    let height = |x: f32, z: f32| w.height(x, z);
    let g = Ground { site: &site, height: &height, cell_m: WorldGenerator::CELL };
    let shape = CarvedShape::new(cfg, w.seed());
    let mut tris = ground_tris(&g, &shape);
    tris.extend(kept_cave(cfg, w.seed(), &g));
    let a = site.to_world(Vec3::new(10.0, 0.5, 0.0));
    let b = site.to_world(Vec3::new(-20.0, 1.0, 0.0));
    let seg = b - a;
    let hit = ray_hit(&tris, a, seg.normalize(), seg.length());
    assert!(hit.is_none(), "the path from the pad into the adit is blocked at {hit:?} m");
}

#[test]
fn floor_is_under_every_point_of_the_path() {
    let w = world();
    let (cfg, site) = placed(&w);
    let height = |x: f32, z: f32| w.height(x, z);
    let g = Ground { site: &site, height: &height, cell_m: WorldGenerator::CELL };
    let shape = CarvedShape::new(cfg, w.seed());
    let mut tris = ground_tris(&g, &shape);
    tris.extend(kept_cave(cfg, w.seed(), &g));
    // The line from the pad to the adit at walking height (y 0.5 to 1.0). The adit ramp falls away
    // under the line near the end, so the test asks for a floor hit within 3 m of a ray that starts
    // 1 m above the line (a hole would miss completely).
    for k in 0..=60 {
        let t = k as f32 / 60.0;
        let local = Vec3::new(10.0, 0.5, 0.0).lerp(Vec3::new(-20.0, 1.0, 0.0), t);
        let o = site.to_world(local + Vec3::Y);
        assert!(ray_hit(&tris, o, Vec3::NEG_Y, 3.0).is_some(), "no floor under local {local:?}");
    }
}

#[test]
fn ceiling_is_closed_above_the_adit_near_the_mouth() {
    let w = world();
    let (cfg, site) = placed(&w);
    let height = |x: f32, z: f32| w.height(x, z);
    let g = Ground { site: &site, height: &height, cell_m: WorldGenerator::CELL };
    let shape = CarvedShape::new(cfg, w.seed());
    let mut tris = ground_tris(&g, &shape);
    tris.extend(kept_cave(cfg, w.seed(), &g));
    // Deeper under the hill (x -12 to -16, where the ground is above the 3.75 m tunnel top). Nearer
    // the mouth the ground is lower than the tunnel top, so the cave is open there (a trench).
    for k in 0..=8 {
        let x = -12.0 - 0.5 * k as f32;
        let o = site.to_world(Vec3::new(x, 1.0, 0.0));
        assert!(ray_hit(&tris, o, Vec3::Y, 5.0).is_some(), "the adit at local x={x} has a window above it");
    }
}

#[test]
fn kept_cave_is_under_the_ground_outside_cut_cells() {
    let w = world();
    let (cfg, site) = placed(&w);
    let height = |x: f32, z: f32| w.height(x, z);
    let g = Ground { site: &site, height: &height, cell_m: WorldGenerator::CELL };
    let shape = CarvedShape::new(cfg, w.seed());
    let mut checked = 0;
    for t in kept_cave(cfg, w.seed(), &g) {
        let c = (t[0] + t[1] + t[2]) / 3.0;
        let s = WorldGenerator::CELL;
        let min = Vec2::new((c.x / s).floor() * s, (c.z / s).floor() * s);
        if cell_is_cut(&shape, &g, min) {
            continue;
        }
        checked += 1;
        assert!(c.y <= height(c.x, c.z) - cfg.site.trim_sink_m + 1e-4, "triangle above ground in an uncut cell at {c:?}");
    }
    assert!(checked > 0, "some kept triangles lie outside the cut cells");
}

#[test]
fn site_has_a_hill_face_behind_the_mouth() {
    let w = world();
    let (cfg, site) = placed(&w);
    let rise = |depth: f32| {
        let p = site.to_world(Vec3::new(-depth, 0.0, 0.0));
        w.height_unpadded(p.x, p.z) - site.origin.y
    };
    let face = rise(cfg.site.face_depth_m);
    let hill = rise(cfg.site.hill_depth_m);
    assert!(face >= cfg.site.face_rise_m - 1e-3, "face rise {face} m at {} m", cfg.site.face_depth_m);
    assert!(hill >= cfg.site.hill_rise_m - 1e-3, "hill rise {hill} m at {} m", cfg.site.hill_depth_m);
}

#[test]
fn pad_border_is_the_pad_grown_by_the_border() {
    let w = world();
    let (cfg, site) = placed(&w);
    let placement = w.mine_placement().expect("the mine is placed");
    let (half, border) = (cfg.site.pad_half_m[0], cfg.site.pad_border_m);
    let at = |x: f32| site.to_world(Vec3::new(x, 0.0, 0.0));
    let inside = at(half);
    assert!(placement.pad_border_contains(inside.x, inside.z), "pad centre is in the pad");
    let edge = at(-border * 0.5);
    assert!(placement.pad_border_contains(edge.x, edge.z), "the border behind the mouth is in");
    let far = at(2.0 * half + border + 1.0);
    assert!(!placement.pad_border_contains(far.x, far.z), "past the border is not");
}
