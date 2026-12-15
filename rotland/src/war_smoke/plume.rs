//! Procedural smoke plume and night base glow particle vertex generation.

use engine::render::particles::ParticleVertex;

use super::columns::SmokeColumn;
use super::config::SmokeConfig;

/// True when `hour` (0..24) falls in the night glow window (wraps across midnight).
pub fn is_night_hour(hour: f32, cfg: &SmokeConfig) -> bool {
    let h = hour.rem_euclid(24.0);
    h >= cfg.night_start_hour || h < cfg.night_end_hour
}

/// Fills `alpha_out` (dark grey tall smoke columns) and `add_out` (night orange base glow).
pub fn build_vertices(
    columns: &[SmokeColumn],
    cfg: &SmokeConfig,
    time: f32,
    is_night: bool,
    ground_y: impl Fn(f32, f32) -> f32,
    alpha_out: &mut Vec<ParticleVertex>,
    add_out: &mut Vec<ParticleVertex>,
) {
    alpha_out.clear();
    add_out.clear();
    for col in columns.iter().take(cfg.max_columns) {
        let [cx, cz] = col.center;
        let gy = ground_y(cx, cz);
        let base_y = gy + cfg.base_offset_m;
        let height = (cfg.height_m * if col.thin { cfg.thin_height_scale } else { 1.0 }).max(1.0);
        let width_scale = if col.thin { cfg.thin_width_scale } else { 1.0 };
        let count = if col.thin {
            cfg.thin_particles_per_column
        } else {
            cfg.particles_per_column
        };
        let col_seed = hash_bytes(col.id.as_bytes());
        let rise_rate = cfg.rise_speed_mps / height;

        for i in 0..count {
            let seed_i = hash_step(col_seed, i as u64);
            let phase_off = unit_f32(seed_i);
            let swirl = unit_f32(hash_step(seed_i, 1)) * std::f32::consts::TAU;
            let t = (time * rise_rate + (i as f32 / count.max(1) as f32) + phase_off).rem_euclid(1.0);
            let y = base_y + t * height;
            let billow = cfg.drift_m * width_scale * t * (0.4 + 0.6 * t);
            let angle = swirl + t * 2.5;
            let x = cx + angle.cos() * billow;
            let z = cz + angle.sin() * billow;
            let size = (cfg.size_base_m + (cfg.size_top_m - cfg.size_base_m) * t) * width_scale;
            let fade_in = (t / 0.08).clamp(0.0, 1.0);
            let fade_out = (1.0 - t).powf(1.25);
            let alpha = (cfg.alpha_max * col.strength * fade_in * fade_out).clamp(0.0, 1.0);
            let color = [
                lerp(cfg.smoke_color_bottom[0], cfg.smoke_color_top[0], t),
                lerp(cfg.smoke_color_bottom[1], cfg.smoke_color_top[1], t),
                lerp(cfg.smoke_color_bottom[2], cfg.smoke_color_top[2], t),
                alpha,
            ];
            alpha_out.push(ParticleVertex {
                pos: [x, y, z],
                size,
                color,
            });
        }

        if is_night && cfg.glow_particles > 0 {
            let glow_h = cfg.glow_height_m * if col.thin { 0.65 } else { 1.0 };
            for g in 0..cfg.glow_particles {
                let seed_g = hash_step(col_seed ^ 0x9E37_79B9, g as u64);
                let phase_g = unit_f32(seed_g) * std::f32::consts::TAU;
                let frac = (g as f32 + 0.35) / cfg.glow_particles as f32;
                let y = gy + cfg.base_offset_m * 0.5 + frac * glow_h;
                let flicker = 0.78 + 0.22 * (time * 3.2 + phase_g).sin();
                let wobble_x = (time * 1.4 + phase_g).cos() * 2.5 * width_scale;
                let wobble_z = (time * 1.1 + phase_g * 1.3).sin() * 2.5 * width_scale;
                let size = cfg.glow_size_m * width_scale * (1.15 - 0.45 * frac);
                let alpha = (cfg.glow_alpha * col.strength * flicker * (1.0 - 0.35 * frac))
                    .clamp(0.0, 1.0);
                add_out.push(ParticleVertex {
                    pos: [cx + wobble_x, y, cz + wobble_z],
                    size,
                    color: [cfg.glow_color[0], cfg.glow_color[1], cfg.glow_color[2], alpha],
                });
            }
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn hash_step(seed: u64, i: u64) -> u64 {
    let mut x = seed ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn unit_f32(h: u64) -> f32 {
    ((h >> 40) as f32) / ((1_u64 << 24) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_col(thin: bool) -> SmokeColumn {
        SmokeColumn {
            id: "halden".into(),
            center: [900.0, 900.0],
            strength: 1.0,
            thin,
        }
    }

    #[test]
    fn column_height_spans_expected_range_and_night_adds_glow() {
        let cfg = SmokeConfig::default();
        let mut alpha = Vec::new();
        let mut add = Vec::new();
        build_vertices(&[test_col(false)], &cfg, 12.0, true, |_, _| 10.0, &mut alpha, &mut add);

        assert_eq!(alpha.len(), cfg.particles_per_column);
        assert_eq!(add.len(), cfg.glow_particles);
        let min_y = alpha.iter().map(|v| v.pos[1]).fold(f32::INFINITY, f32::min);
        let max_y = alpha.iter().map(|v| v.pos[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!(min_y >= 10.0 + cfg.base_offset_m);
        assert!(max_y <= 10.0 + cfg.base_offset_m + cfg.height_m);
        assert!(max_y - min_y >= 80.0);
        // Base glow sits near ground height
        assert!(add.iter().all(|v| v.pos[1] < 10.0 + cfg.base_offset_m + cfg.glow_height_m));
    }

    #[test]
    fn daytime_produces_no_additive_glow() {
        let cfg = SmokeConfig::default();
        let mut alpha = Vec::new();
        let mut add = Vec::new();
        build_vertices(&[test_col(false)], &cfg, 5.0, false, |_, _| 0.0, &mut alpha, &mut add);
        assert_eq!(alpha.len(), cfg.particles_per_column);
        assert!(add.is_empty());
    }

    #[test]
    fn thin_column_is_smaller_and_shorter() {
        let cfg = SmokeConfig::default();
        let mut full_a = Vec::new();
        let mut thin_a = Vec::new();
        let mut add = Vec::new();
        build_vertices(&[test_col(false)], &cfg, 0.0, false, |_, _| 0.0, &mut full_a, &mut add);
        build_vertices(&[test_col(true)], &cfg, 0.0, false, |_, _| 0.0, &mut thin_a, &mut add);

        let max_full_y = full_a.iter().map(|v| v.pos[1]).fold(0.0_f32, f32::max);
        let max_thin_y = thin_a.iter().map(|v| v.pos[1]).fold(0.0_f32, f32::max);
        assert!(max_thin_y < max_full_y);
        let avg_full_sz = full_a.iter().map(|v| v.size).sum::<f32>() / full_a.len() as f32;
        let avg_thin_sz = thin_a.iter().map(|v| v.size).sum::<f32>() / thin_a.len() as f32;
        assert!(avg_thin_sz < avg_full_sz);
    }

    #[test]
    fn is_night_hour_wraps_midnight() {
        let cfg = SmokeConfig::default();
        assert!(is_night_hour(22.0, &cfg));
        assert!(is_night_hour(2.0, &cfg));
        assert!(!is_night_hour(12.0, &cfg));
        assert!(!is_night_hour(6.5, &cfg));
    }
}
