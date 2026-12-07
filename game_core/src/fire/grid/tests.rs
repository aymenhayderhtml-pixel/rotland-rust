//! Grid tests: the burning cap and the cached fast path against an uncached reference.

use super::*;
use crate::fire::config::{FireConfig, FuelKind};
use crate::fire::spread::{roll, spread_rate};
use glam::Vec2;

fn test_cfg() -> FireConfig {
    FireConfig::load().expect("data/fire.json loads")
}

fn ignite_area_uncached_ref(
    grid: &mut FireGrid,
    centre: Vec2,
    radius: f32,
    pool_s: f32,
    sample: &impl Fn(Vec2) -> FuelKind,
    safe: &impl Fn(Vec2) -> bool,
) -> usize {
    let cell_m = grid.cfg.cell_m;
    let reach = (radius / cell_m).ceil() as i32 + 1;
    let (cx, cz) = grid.cell_of(centre);
    let mut lit = 0;
    for dz in -reach..=reach {
        for dx in -reach..=reach {
            let cell = (cx + dx, cz + dz);
            let c = grid.centre(cell);
            if c.distance(centre) > radius || grid.cells.contains_key(&cell) || safe(c) {
                continue;
            }
            if grid.counts().burning >= grid.cfg.max_burning {
                return lit;
            }
            let kind = grid.fuel_at(cell, sample);
            let def = grid.cfg.fuel.def(kind);
            if def.burnable {
                grid.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: def.burn_s, pool: false });
                lit += 1;
            } else if pool_s > 0.0 && kind == FuelKind::Bare {
                grid.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: pool_s, pool: true });
                lit += 1;
            }
        }
    }
    lit
}

fn step_uncached_ref(
    grid: &mut FireGrid,
    dt: f32,
    env: &FireEnv,
    centre: Vec2,
    sample: &impl Fn(Vec2) -> FuelKind,
    safe: &impl Fn(Vec2) -> bool,
) {
    if !(dt.is_finite() && dt > 0.0) {
        return;
    }
    grid.step_no += 1;
    let wet = env.wetness.clamp(0.0, 1.0);
    let quenched = env.raining || wet >= grid.cfg.wet_out;
    let sim_r = grid.cfg.sim_radius_m;
    let active: Vec<((i32, i32), CellState)> = grid
        .cells
        .iter()
        .filter(|(_, s)| matches!(s, CellState::Burning { .. }))
        .map(|(k, s)| (*k, *s))
        .collect();
    let mut lit: Vec<((i32, i32), f32)> = Vec::new();
    for (key, state) in active {
        let CellState::Burning { mut intensity, mut left_s, pool } = state else { continue };
        if quenched {
            intensity -= grid.cfg.douse_per_s * dt;
            if intensity <= 0.0 {
                grid.cells.remove(&key);
            } else {
                grid.cells.insert(key, CellState::Burning { intensity, left_s, pool });
            }
            continue;
        }
        intensity = (intensity + grid.cfg.rise_per_s * dt).min(1.0);
        left_s -= dt;
        if left_s <= 0.0 {
            if pool {
                grid.cells.remove(&key);
            } else {
                grid.cells.insert(key, CellState::Burnt);
                grid.burnt.push_back(key);
                grid.trim_burnt();
            }
            continue;
        }
        grid.cells.insert(key, CellState::Burning { intensity, left_s, pool });
        if pool || grid.centre(key).distance(centre) > sim_r {
            continue;
        }
        for (i, (dx, dz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
            let nb = (key.0 + dx, key.1 + dz);
            if grid.cells.contains_key(&nb) || safe(grid.centre(nb)) {
                continue;
            }
            let kind = grid.fuel_at(nb, sample);
            let def = grid.cfg.fuel.def(kind);
            let dir = Vec2::new(dx as f32, dz as f32);
            let rate = spread_rate(&grid.cfg, &def, intensity, dir, env.wind, wet);
            let step_tag = grid.step_no.wrapping_mul(4).wrapping_add(i as u64);
            if rate > 0.0 && roll(grid.seed, nb, step_tag) < rate * dt {
                lit.push((nb, def.burn_s));
            }
        }
    }
    for (nb, burn_s) in lit {
        if grid.cells.contains_key(&nb) || grid.counts().burning >= grid.cfg.max_burning {
            continue;
        }
        let intensity = grid.cfg.ignite_intensity;
        grid.cells.insert(nb, CellState::Burning { intensity, left_s: burn_s, pool: false });
    }
}

#[test]
fn burning_cap_is_respected() {
    let mut cfg = test_cfg();
    cfg.max_burning = 2;
    let mut grid = FireGrid::new(cfg, 7);
    let grass = |_: Vec2| FuelKind::Grass;
    let nowhere = |_: Vec2| false;
    let lit = grid.ignite_area(Vec2::ZERO, 20.0, 0.0, &grass, &nowhere);
    assert_eq!(lit, 2);
    assert!(grid.counts().burning <= 2);

    let env = FireEnv { wind: Vec2::new(3.0, 0.0), wetness: 0.0, raining: false };
    for _ in 0..25 {
        grid.step(0.2, &env, Vec2::ZERO, &grass, &nowhere);
        assert!(grid.counts().burning <= 2);
    }
}

#[test]
fn cached_burning_count_matches_uncached_on_small_grid() {
    let mut cfg = test_cfg();
    cfg.max_burning = 9;
    let mut fast = FireGrid::new(cfg.clone(), 42);
    let mut reference = FireGrid::new(cfg, 42);

    let sample = |p: Vec2| {
        if (p.x as i32 + p.y as i32).rem_euclid(5) == 0 {
            FuelKind::Bare
        } else {
            FuelKind::Grass
        }
    };
    let safe = |p: Vec2| p.x < -8.0;

    let lit_fast = fast.ignite_area(Vec2::ZERO, 4.0, 2.0, &sample, &safe);
    let lit_ref = ignite_area_uncached_ref(&mut reference, Vec2::ZERO, 4.0, 2.0, &sample, &safe);
    assert_eq!(lit_fast, lit_ref);
    assert_eq!(fast.cells, reference.cells);

    let env = FireEnv { wind: Vec2::new(3.5, 1.0), wetness: 0.1, raining: false };
    for _ in 0..30 {
        fast.step(0.25, &env, Vec2::ZERO, &sample, &safe);
        step_uncached_ref(&mut reference, 0.25, &env, Vec2::ZERO, &sample, &safe);
        assert_eq!(fast.cells, reference.cells);
        assert_eq!(fast.burnt, reference.burnt);
        assert_eq!(fast.counts(), reference.counts());
    }
}
