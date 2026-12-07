//! Renders a top-down biome + hillshade PNG map of the world centred on the camp.
//!
//! Usage:
//! `cargo run --release -p world --example worldmap -- --seed=42 --size=12000 --px=1200 --out=/tmp/worldmap.png`

use std::time::Instant;

use glam::{Vec2, Vec3};
use world::biome::registry::BiomeRegistry;
use world::{BiomeId, WorldGenerator};

#[path = "worldmap/args.rs"]
mod args;
#[path = "worldmap/draw.rs"]
mod draw;
#[path = "worldmap/pixels.rs"]
mod pixels;
#[path = "worldmap/png.rs"]
mod png;

use args::{parse_args, Args};
use draw::{draw_bridges, draw_roads, draw_rivers, draw_towns};
use pixels::{blend_pixel, mix_u8, set_pixel};
use png::write_rgb_png;

const CAMP_DOT_RADIUS_PX: i32 = 3; // new: DECISIONS 2026-11-25
const CAMP_OUTLINE_RADIUS_PX: i32 = 4; // new: DECISIONS 2026-11-25

/// Per-pixel terrain samples, kept for the shading and edge passes.
struct MapData {
    heights: Vec<f32>,
    base_rgb: Vec<[u8; 3]>,
    tiers: Vec<u8>,
    in_outer: Vec<bool>,
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("worldmap: {e}");
            std::process::exit(2);
        }
    };

    let started = Instant::now();
    let generator = match WorldGenerator::from_data_dir(args.seed, paths::repo_path("data")) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("worldmap: failed to build world generator: {e}");
            std::process::exit(1);
        }
    };
    let registry = match BiomeRegistry::load() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("worldmap: failed to load data/biomes.json: {e}");
            std::process::exit(1);
        }
    };

    let camp = generator
        .settlements()
        .first()
        .map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));

    let px = args.px;
    let total = px * px;
    let step = args.size_m / px as f32;
    let half = args.size_m * 0.5;
    let origin_x = camp.x - half;
    let origin_z = camp.y - half;

    let mut counts = [0usize; BiomeId::ALL.len()];
    let data = sample_map(&generator, &registry, px, step, origin_x, origin_z, &mut counts);
    let mut rgb = shade_map(&data, px, step);
    draw_edges(&mut rgb, &data, px);
    draw_rivers(&mut rgb, &generator, origin_x, origin_z, step, px);
    draw_roads(&mut rgb, &generator, origin_x, origin_z, step, px);
    draw_bridges(&mut rgb, &generator, origin_x, origin_z, step, px);
    draw_towns(&mut rgb, &generator, origin_x, origin_z, step, px);
    draw_camp(&mut rgb, px);
    write_output(&args, px, &rgb);
    print_summary(&args, px, total, &counts, started);
}

/// Samples height, biome colour, tier and outer ring for every pixel, and counts biomes.
fn sample_map(
    generator: &WorldGenerator,
    registry: &BiomeRegistry,
    px: usize,
    step: f32,
    origin_x: f32,
    origin_z: f32,
    counts: &mut [usize],
) -> MapData {
    let total = px * px;
    let mut heights = vec![0.0f32; total];
    let mut base_rgb = vec![[0u8; 3]; total];
    let mut tiers = vec![0u8; total];
    let mut in_outer = vec![false; total];

    for py in 0..px {
        let wz = origin_z + (py as f32 + 0.5) * step;
        let row = py * px;
        for px_i in 0..px {
            let wx = origin_x + (px_i as f32 + 0.5) * step;
            let idx = row + px_i;

            heights[idx] = generator.height(wx, wz);
            let sample = generator.biome_sample(wx, wz);
            counts[sample.primary as usize] += 1;
            tiers[idx] = sample.tier;
            in_outer[idx] = sample.outer > 0.0;

            let c0 = registry.get(sample.primary).map_color;
            let c1 = registry.get(sample.secondary).map_color;
            let t = sample.blend.clamp(0.0, 1.0);
            base_rgb[idx] = [
                mix_u8(c0[0], c1[0], t),
                mix_u8(c0[1], c1[1], t),
                mix_u8(c0[2], c1[2], t),
            ];
        }
    }

    MapData {
        heights,
        base_rgb,
        tiers,
        in_outer,
    }
}

/// Applies hillshade from neighbouring heights so ridges and mountains stand out.
fn shade_map(data: &MapData, px: usize, step: f32) -> Vec<u8> {
    let total = px * px;
    let sun = Vec3::new(-0.55, 0.72, -0.42).normalize(); // new: DECISIONS 2026-11-25
    let mut rgb = vec![0u8; total * 3];
    for py in 0..px {
        let y_up = py.saturating_sub(1);
        let y_dn = (py + 1).min(px - 1);
        for px_i in 0..px {
            let x_lt = px_i.saturating_sub(1);
            let x_rt = (px_i + 1).min(px - 1);
            let idx = py * px + px_i;

            let h = data.heights[idx];
            let dx = (data.heights[py * px + x_rt] - data.heights[py * px + x_lt]) / (2.0 * step);
            let dz = (data.heights[y_dn * px + px_i] - data.heights[y_up * px + px_i]) / (2.0 * step);
            let normal = Vec3::new(-dx, 1.0, -dz).normalize();

            // Combine directional hillshade with gentle elevation lift.
            let hill = 0.55 + 0.55 * normal.dot(sun).clamp(0.0, 1.0); // new: DECISIONS 2026-11-25
            let elev = 0.92 + 0.18 * ((h + 10.0) / 80.0).clamp(0.0, 1.0); // new: DECISIONS 2026-11-25
            let shade = (hill * elev).clamp(0.45, 1.2); // new: DECISIONS 2026-11-25

            let base = data.base_rgb[idx];
            let out = idx * 3;
            rgb[out] = (base[0] as f32 * shade).round().clamp(0.0, 255.0) as u8;
            rgb[out + 1] = (base[1] as f32 * shade).round().clamp(0.0, 255.0) as u8;
            rgb[out + 2] = (base[2] as f32 * shade).round().clamp(0.0, 255.0) as u8;
        }
    }
    rgb
}

/// Draws 1 px ring at core_radius (core -> outer transition) and thin rings at tier borders.
fn draw_edges(rgb: &mut [u8], data: &MapData, px: usize) {
    for py in 0..px.saturating_sub(1) {
        for px_i in 0..px.saturating_sub(1) {
            let idx = py * px + px_i;
            let right = idx + 1;
            let down = idx + px;

            let is_core_edge =
                data.in_outer[idx] != data.in_outer[right] || data.in_outer[idx] != data.in_outer[down];
            let is_tier_edge =
                data.tiers[idx] != data.tiers[right] || data.tiers[idx] != data.tiers[down];

            if is_core_edge {
                blend_pixel(rgb, idx, [255, 255, 255], 0.85); // new: DECISIONS 2026-11-25
            } else if is_tier_edge {
                blend_pixel(rgb, idx, [30, 24, 20], 0.55); // new: DECISIONS 2026-11-25
            }
        }
    }
}

/// Draws the camp as a white dot at the centre with a thin dark outline.
fn draw_camp(rgb: &mut [u8], px: usize) {
    let cx = (px / 2) as i32;
    let cy = (px / 2) as i32;
    for dy in -CAMP_OUTLINE_RADIUS_PX..=CAMP_OUTLINE_RADIUS_PX {
        for dx in -CAMP_OUTLINE_RADIUS_PX..=CAMP_OUTLINE_RADIUS_PX {
            let x = cx + dx;
            let y = cy + dy;
            if x < 0 || y < 0 || x >= px as i32 || y >= px as i32 {
                continue;
            }
            let d2 = dx * dx + dy * dy;
            let idx = y as usize * px + x as usize;
            if d2 <= CAMP_DOT_RADIUS_PX * CAMP_DOT_RADIUS_PX {
                set_pixel(rgb, idx, [255, 255, 255]);
            } else if d2 <= CAMP_OUTLINE_RADIUS_PX * CAMP_OUTLINE_RADIUS_PX {
                set_pixel(rgb, idx, [20, 20, 20]);
            }
        }
    }
}

/// Creates the output folder if needed and writes the PNG.
fn write_output(args: &Args, px: usize, rgb: &[u8]) {
    if let Some(parent) = args.out.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        eprintln!("worldmap: cannot create {}: {e}", parent.display());
        std::process::exit(1);
    }

    if let Err(e) = write_rgb_png(&args.out, px as u32, px as u32, rgb) {
        eprintln!("worldmap: failed to write {}: {e}", args.out.display());
        std::process::exit(1);
    }
}

/// Prints where the map went and each biome's area share.
fn print_summary(args: &Args, px: usize, total: usize, counts: &[usize], started: Instant) {
    println!(
        "World map written to {} (seed={}, size={}m, px={}, {:.2}s)",
        args.out.display(),
        args.seed,
        args.size_m,
        px,
        started.elapsed().as_secs_f64()
    );
    println!("Biome area share:");
    for id in BiomeId::ALL {
        let pct = counts[id as usize] as f64 * 100.0 / total as f64;
        println!("  {:<10} {:6.2}%", id.key(), pct);
    }
}
