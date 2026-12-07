//! Rooftop link candidate search: partner edges, plank heights, step crates and ladders.

use glam::{Vec2, Vec3};

use crate::metro::climb::roof_deck_y;
use crate::metro::config::RooftopsConfig;
use crate::metro::state::MetroWorld;
use crate::metro::styles::{StyleDef, style_for};
use crate::metro::towers::TowerSpot;

use super::*;

pub(super) fn is_valid_partner(metro: &MetroWorld, src: usize, dst: usize) -> bool {
    if src == dst {
        return false;
    }
    let t = &metro.towers[dst];
    !t.landmark && !metro.damage.tower_is_replaced(dst) && !metro.damage.tower_is_burnt(t.block)
}

fn tower_axes(t: &TowerSpot) -> [Vec2; 4] {
    let (s, c) = t.yaw.sin_cos();
    let u = Vec2::new(c, -s);
    let v = Vec2::new(s, c);
    [u, -u, v, -v]
}

/// A facing pair of tower edges, with the gap, overlap and overlap midpoint between them.
struct Edge {
    normal: Vec2,
    a_edge: f32,
    b_edge: f32,
    gap: f32,
    overlap: f32,
    ov_mid: f32,
}

/// Roof heights used to place a plank and its ladder.
struct PlankHeights {
    deck_a: f32,
    deck_b: f32,
    plank_y: f32,
    higher_deck: f32,
    dh: f32,
}

pub(super) fn build_candidate(
    metro: &MetroWorld,
    styles: &[StyleDef],
    ground_y: f32,
    src: usize,
    dst: usize,
) -> Option<LinkCandidate> {
    let cfg = &metro.config.rooftops;
    let a = &metro.towers[src];
    let b = &metro.towers[dst];
    let style_a = style_for(styles, a.style)?;
    let style_b = style_for(styles, b.style)?;

    let edge = best_edge(a, b, cfg)?;
    let Edge { normal: n_a, a_edge, b_edge, gap, overlap, ov_mid } = edge;
    let t_a = Vec2::new(-n_a.y, n_a.x);

    let mut lengths = cfg.plank_lengths.clone();
    lengths.sort_unstable();
    let plank_length = lengths
        .into_iter()
        .find(|&l| l as f32 >= gap + PLANK_REST_M)?;

    let heights = plank_heights(a, b, style_a, style_b, cfg, ground_y)?;
    let PlankHeights { deck_a, deck_b, plank_y, higher_deck, .. } = heights;

    // Place the plank so it never cuts into a taller tower's upper hull box.
    let half_l = plank_length as f32 * 0.5;
    let gap_mid = 0.5 * (a_edge + b_edge);
    let plank_along = if plank_y >= higher_deck {
        gap_mid
    } else if deck_b > deck_a {
        b_edge - half_l - 0.05 // new: DECISIONS 2026-11-27 (hull-box clearance)
    } else {
        a_edge + half_l + 0.05 // new: DECISIONS 2026-11-27 (hull-box clearance)
    };
    let plank_xz = n_a * plank_along + t_a * ov_mid;
    let plank_yaw = n_a.x.atan2(n_a.y);
    let plank_pos = Vec3::new(plank_xz.x, plank_y, plank_xz.y);

    if plank_hits_any_tower(metro, styles, ground_y, plank_xz, plank_yaw, half_l, plank_y) {
        return None;
    }

    let edge_a_xz = n_a * a_edge + t_a * ov_mid;
    let edge_b_xz = n_a * b_edge + t_a * ov_mid;
    let (step_crate_from, step_crate_to) =
        step_crates(plank_y, &heights, edge_a_xz, edge_b_xz, n_a);
    let (ladder, ladder_seg_count) = make_ladder(&heights, cfg, edge_a_xz, edge_b_xz, n_a, src, dst);

    Some(LinkCandidate {
        partner: dst,
        gap,
        overlap,
        plank_length,
        plank_pos,
        plank_yaw,
        plank_y,
        step_crate_from,
        step_crate_to,
        ladder,
        ladder_seg_count,
    })
}

/// Finds the first facing pair of tower edges close enough to bridge.
fn best_edge(a: &TowerSpot, b: &TowerSpot, cfg: &RooftopsConfig) -> Option<Edge> {
    let axes_a = tower_axes(a);
    let axes_b = tower_axes(b);

    let mut best_edge: Option<Edge> = None;
    for n_a in axes_a {
        if !axes_b.iter().any(|&n_b| n_a.dot(n_b) < -PARALLEL_DOT) {
            continue;
        }
        let t_a = Vec2::new(-n_a.y, n_a.x);
        let a_edge = a.pos.dot(n_a) + a.half.x;
        let b_edge = b.pos.dot(n_a) - b.half.x;
        let gap = b_edge - a_edge;
        if !(MIN_GAP_M..=cfg.max_gap_m).contains(&gap) {
            continue;
        }
        let a_t = a.pos.dot(t_a);
        let b_t = b.pos.dot(t_a);
        let ov_min = (a_t - a.half.x).max(b_t - b.half.x);
        let ov_max = (a_t + a.half.x).min(b_t + b.half.x);
        let overlap = ov_max - ov_min;
        if overlap < cfg.min_overlap_m {
            continue;
        }
        let ov_mid = 0.5 * (ov_min + ov_max);
        best_edge = Some(Edge { normal: n_a, a_edge, b_edge, gap, overlap, ov_mid });
        break;
    }
    best_edge
}

/// Plank height above the two roof decks, or None when the drop is too steep.
fn plank_heights(
    a: &TowerSpot,
    b: &TowerSpot,
    style_a: &StyleDef,
    style_b: &StyleDef,
    cfg: &RooftopsConfig,
    ground_y: f32,
) -> Option<PlankHeights> {
    let deck_a = roof_deck_y(a, style_a, ground_y);
    let deck_b = roof_deck_y(b, style_b, ground_y);
    let para_a = cfg.parapet_top.for_style(a.style);
    let para_b = cfg.parapet_top.for_style(b.style);
    let plank_y = if deck_a <= deck_b { deck_a + para_a } else { deck_b + para_b };
    let higher_deck = deck_a.max(deck_b);
    let dh = higher_deck - plank_y;
    if dh > cfg.max_drop_m {
        return None;
    }
    Some(PlankHeights { deck_a, deck_b, plank_y, higher_deck, dh })
}

/// Step crates on each edge when the plank sits above that roof.
fn step_crates(
    plank_y: f32,
    heights: &PlankHeights,
    edge_a_xz: Vec2,
    edge_b_xz: Vec2,
    n_a: Vec2,
) -> (Option<Vec3>, Option<Vec3>) {
    let step_crate_from = (plank_y - heights.deck_a > STEP_CRATE_THRESHOLD_M).then(|| {
        let p = edge_a_xz - n_a * STEP_CRATE_INSET_M;
        Vec3::new(p.x, heights.deck_a, p.y)
    });
    let step_crate_to = (plank_y - heights.deck_b > STEP_CRATE_THRESHOLD_M).then(|| {
        let p = edge_b_xz + n_a * STEP_CRATE_INSET_M;
        Vec3::new(p.x, heights.deck_b, p.y)
    });
    (step_crate_from, step_crate_to)
}

/// Ladder from the lower edge to the higher deck, with its segment count.
fn make_ladder(
    heights: &PlankHeights,
    cfg: &RooftopsConfig,
    edge_a_xz: Vec2,
    edge_b_xz: Vec2,
    n_a: Vec2,
    src: usize,
    dst: usize,
) -> (Option<ClimbLadder>, usize) {
    if heights.dh <= cfg.flat_step_m {
        return (None, 0);
    }
    let (taller_edge, inward) = if heights.deck_b > heights.deck_a {
        (edge_b_xz, n_a)
    } else {
        (edge_a_xz, -n_a)
    };
    let foot_xz = taller_edge - inward * LADDER_WALL_CLEAR_M;
    let deck_xz = taller_edge + inward * LADDER_DECK_INSET_M;
    let segs = heights.dh.ceil().max(1.0) as usize;
    (
        Some(ClimbLadder {
            foot: Vec3::new(foot_xz.x, heights.plank_y, foot_xz.y),
            deck: Vec3::new(deck_xz.x, heights.higher_deck, deck_xz.y),
            id: format!("metro_roof_{src}_{dst}"),
        }),
        segs,
    )
}

/// Checks whether the plank's 3D box overlaps any standing tower's upper hull box.
fn plank_hits_any_tower(
    metro: &MetroWorld,
    styles: &[StyleDef],
    ground_y: f32,
    plank_xz: Vec2,
    plank_yaw: f32,
    half_l: f32,
    plank_y: f32,
) -> bool {
    let plank_y_lo = plank_y + 0.02; // new: DECISIONS 2026-11-27 (plank contact tolerance)
    let plank_y_hi = plank_y + PLANK_THICK_M;
    for (idx, t) in metro.towers.iter().enumerate() {
        if metro.damage.tower_is_replaced(idx) {
            continue;
        }
        let Some(style) = style_for(styles, t.style) else {
            continue;
        };
        let hull_lo = ground_y
            + if style.base_height > 0.0 {
                style.base_height
            } else {
                DEFAULT_BASE_HEIGHT
            };
        let hull_hi = if t.landmark {
            ground_y + t.height
        } else {
            roof_deck_y(t, style, ground_y)
        };
        if plank_y_hi <= hull_lo || plank_y_lo >= hull_hi {
            continue;
        }
        if obb_overlaps_square(
            plank_xz,
            Vec2::new(PLANK_HALF_WIDTH_M, half_l),
            plank_yaw,
            t.pos,
            t.half.x,
            t.yaw,
        ) {
            return true;
        }
    }
    false
}
