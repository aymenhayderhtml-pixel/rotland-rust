//! Rooftop plank bridges and ladders linking climbable / fire-escape roofs to nearby roofs. Pure logic.

use std::collections::HashSet;

use glam::{Vec2, Vec3};

use crate::metro::climb::{ClimbChunk, ClimbLadder, climb_towers};
use crate::metro::fire_escapes::fire_escape_towers;
use crate::metro::loot_helpers::in_chunk;
use crate::metro::state::MetroWorld;
use crate::metro::styles::default_styles;
use crate::scatter::PropInstance;

const MIN_GAP_M: f32 = 1.5; // new: DECISIONS 2026-11-27 (R43-02 minimum edge gap)
const PLANK_REST_M: f32 = 2.0; // new: DECISIONS 2026-11-27 (1 m resting on each side)
const PLANK_HALF_WIDTH_M: f32 = 0.6; // new: DECISIONS 2026-11-27 (1.2 m wide plank)
const PLANK_THICK_M: f32 = 0.12; // new: DECISIONS 2026-11-27 (hull-box clearance check)
const STEP_CRATE_THRESHOLD_M: f32 = 0.3; // new: DECISIONS 2026-11-27 (R43-02 parapet step threshold)
const STEP_CRATE_INSET_M: f32 = 0.6; // new: DECISIONS 2026-11-27 (step crate inside parapet)
const LADDER_WALL_CLEAR_M: f32 = 0.15; // new: DECISIONS 2026-11-27 (ladder foot outside taller wall)
const LADDER_DECK_INSET_M: f32 = 1.0; // new: DECISIONS 2026-11-27 (R43-02 deck point 1 m inside)
const PARALLEL_DOT: f32 = 0.999; // new: DECISIONS 2026-11-27 (~2.5 deg tolerance)
const DEFAULT_BASE_HEIGHT: f32 = 7.6; // data: metro.json baseHeight

/// One rooftop link (plank bridge + optional step crates and ladder) between two towers.
#[derive(Debug, Clone, PartialEq)]
pub struct RoofLink {
    pub from_tower: usize,
    pub to_tower: usize,
    pub gap: f32,
    pub overlap: f32,
    pub plank_length: u32,
    pub plank_pos: Vec3,
    pub plank_yaw: f32,
    pub plank_y: f32,
    pub step_crate_from: Option<Vec3>,
    pub step_crate_to: Option<Vec3>,
    pub ladder: Option<ClimbLadder>,
    pub ladder_seg_count: usize,
}

#[derive(Clone)]
struct LinkCandidate {
    partner: usize,
    gap: f32,
    overlap: f32,
    plank_length: u32,
    plank_pos: Vec3,
    plank_yaw: f32,
    plank_y: f32,
    step_crate_from: Option<Vec3>,
    step_crate_to: Option<Vec3>,
    ladder: Option<ClimbLadder>,
    ladder_seg_count: usize,
}

/// Plans every rooftop link from climbable and fire-escape towers to nearby standing roofs.
pub fn roof_links(metro: &MetroWorld) -> Vec<RoofLink> {
    let styles = default_styles();
    let cfg = &metro.config.rooftops;
    let ground_y = metro.layout.site.ground_y;

    let mut sources: Vec<usize> = climb_towers(metro)
        .into_iter()
        .map(|c| c.tower)
        .chain(fire_escape_towers(metro))
        .collect();
    sources.sort_unstable();
    sources.dedup();

    let mut seen_pairs: HashSet<(usize, usize)> = HashSet::new();
    let mut links = Vec::new();

    for src in sources {
        let mut candidates: Vec<LinkCandidate> = (0..metro.towers.len())
            .filter(|&dst| is_valid_partner(metro, src, dst))
            .filter_map(|dst| build_candidate(metro, styles, ground_y, src, dst))
            .collect();

        candidates.sort_by(|a, b| {
            a.gap
                .partial_cmp(&b.gap)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.partner.cmp(&b.partner))
        });

        let mut taken = 0;
        for c in candidates {
            if taken >= cfg.links_per_tower {
                break;
            }
            let pair = (src.min(c.partner), src.max(c.partner));
            if !seen_pairs.insert(pair) {
                continue;
            }
            links.push(RoofLink {
                from_tower: src,
                to_tower: c.partner,
                gap: c.gap,
                overlap: c.overlap,
                plank_length: c.plank_length,
                plank_pos: c.plank_pos,
                plank_yaw: c.plank_yaw,
                plank_y: c.plank_y,
                step_crate_from: c.step_crate_from,
                step_crate_to: c.step_crate_to,
                ladder: c.ladder,
                ladder_seg_count: c.ladder_seg_count,
            });
            taken += 1;
        }
    }
    links
}

/// Emits rooftop plank, step-crate and ladder props/ladders whose plank centre falls in `chunk`.
pub fn rooftops_in_chunk(metro: &MetroWorld, chunk: (i32, i32)) -> ClimbChunk {
    let mut out = ClimbChunk {
        pois: Vec::new(),
        props: Vec::new(),
        crates: Vec::new(),
        ladders: Vec::new(),
        boxes: Vec::new(),
    };
    for link in roof_links(metro) {
        if !in_chunk(link.plank_pos.x, link.plank_pos.z, chunk) {
            continue;
        }
        out.props.push(PropInstance::new(
            format!("roof_plank_{}", link.plank_length),
            link.plank_pos,
            link.plank_yaw,
            1.0,
        ));
        if let Some(pos) = link.step_crate_from {
            out.props.push(PropInstance::new("roof_step_crate", pos, link.plank_yaw, 1.0));
        }
        if let Some(pos) = link.step_crate_to {
            out.props.push(PropInstance::new("roof_step_crate", pos, link.plank_yaw, 1.0));
        }
        if let Some(ladder) = &link.ladder {
            let flat = Vec2::new(ladder.deck.x - ladder.foot.x, ladder.deck.z - ladder.foot.z);
            let yaw = flat.x.atan2(flat.y);
            for k in 0..link.ladder_seg_count {
                let seg_pos = Vec3::new(ladder.foot.x, ladder.foot.y + k as f32, ladder.foot.z);
                out.props.push(PropInstance::new("roof_ladder_seg", seg_pos, yaw, 1.0));
            }
            out.ladders.push(ladder.clone());
        }
    }
    out
}


mod candidate;
mod geometry;

use candidate::{build_candidate, is_valid_partner};
pub(crate) use geometry::obb_overlaps_square;
