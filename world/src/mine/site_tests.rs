//! Tests for the mine's world site: placement, pad, ground cuts and surface trimming (MINE-2A).

use glam::{IVec2, Vec2, Vec3};

use super::site::{cover_margins, pad_height, MineSite};
use super::{blocks_near_mine, build_block, trim_above_ground, CarvedShape, MineConfig};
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

#[test]
fn trimmed_cave_triangles_stay_under_the_ground() {
    let w = world();
    let (cfg, site) = placed(&w);
    let height = |x: f32, z: f32| w.height(x, z);
    let near: Vec<_> = blocks_near_mine(cfg)
        .into_iter()
        .filter(|b| (b.as_vec3() * cfg.block_m).truncate().length() < 60.0)
        .take(3)
        .collect();
    for block in near {
        let mut mesh = build_block(cfg, w.seed(), block, cfg.voxel_m);
        trim_above_ground(&mut mesh, cfg, &site, &height);
        for t in mesh.indices.as_chunks::<3>().0 {
            let c = (mesh.positions[t[0] as usize] + mesh.positions[t[1] as usize] + mesh.positions[t[2] as usize]) / 3.0;
            let wc = site.to_world(c);
            assert!(wc.y <= height(wc.x, wc.z) - cfg.site.trim_sink_m + 1e-4, "triangle above ground at {wc:?}");
        }
    }
}
