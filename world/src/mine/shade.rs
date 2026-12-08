//! Vertex colours for the cave rock: rock band by depth, small noise variation, ore tint near ore
//! spots, baked ambient occlusion (sampled a little out along the air-facing normal) and darker floors.

use glam::Vec3;

use super::config::{MineConfig, Ore};
use super::sdf::CarvedShape;

fn rgb_to_vec(rgb: [u8; 3]) -> Vec3 {
    Vec3::from_array(rgb.map(|c| f32::from(c) / f32::from(u8::MAX)))
}

/// Rock colour of the band that applies at this depth (metres below the mouth).
fn band_rgb(cfg: &MineConfig, depth: f32) -> Vec3 {
    let bands = &cfg.colors.bands;
    // Bands are listed from the top down; the deepest one that applies wins.
    let band = bands
        .iter()
        .rev()
        .find(|b| depth >= b.from_depth_m)
        .unwrap_or(&bands[0]);
    rgb_to_vec(band.rgb)
}

/// Baked occlusion in 0..1 (1 = fully closed in): how much rock is near `p` along `air_n`.
fn occlusion(cfg: &MineConfig, shape: &CarvedShape, p: Vec3, air_n: Vec3) -> f32 {
    let steps = &cfg.colors.ao_steps;
    let weights = &cfg.colors.ao_weights;
    let mut sum = 0.0;
    let mut total = 0.0;
    for (&step, &w) in steps.iter().zip(weights.iter()) {
        // In open air the distance is -step; touching rock gives 0 or more.
        let s = shape.distance(p + air_n * step);
        sum += w * (1.0 + s / step).clamp(0.0, 1.0);
        total += w;
    }
    if total > 0.0 { sum / total } else { 0.0 }
}

/// Colours (RGBA) for each vertex. `normals` point into the rock (SDF gradient).
pub fn vertex_colors(
    cfg: &MineConfig,
    shape: &CarvedShape,
    positions: &[Vec3],
    normals: &[Vec3],
    ores: &[(Ore, Vec3)],
) -> Vec<[u8; 4]> {
    let c = &cfg.colors;
    positions
        .iter()
        .zip(normals.iter())
        .map(|(&p, &grad)| {
            let air_n = -grad.normalize_or_zero();
            let mut col = band_rgb(cfg, (-p.y).max(0.0));
            col *= 1.0 + c.noise_variation * shape.noise_at(p);
            for &(ore, pos) in ores {
                let Some(&rgb) = c.ore_rgb.get(&ore) else { continue };
                let w = 1.0 - p.distance(pos) / c.ore_radius_m;
                if w > 0.0 {
                    col = col.lerp(rgb_to_vec(rgb), c.ore_tint * w);
                }
            }
            col *= 1.0 - c.ao_strength * occlusion(cfg, shape, p, air_n);
            if air_n.y > c.floor_up_dot {
                col *= c.floor_darken;
            }
            let scale = f32::from(u8::MAX);
            let byte = |v: f32| (v.clamp(0.0, 1.0) * scale).round() as u8;
            [byte(col.x), byte(col.y), byte(col.z), u8::MAX]
        })
        .collect()
}
