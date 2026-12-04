//! Placement of the camp stable (horse pen) and kennel (dog pen) props.

use glam::{Vec2, Vec3};

use super::types::CampLayoutConfigData;
use crate::scatter::PropInstance;
use crate::settlement::SettlementSite;

/// The two pens a camp can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenKind {
    Stable,
    Kennel,
}

/// Where one pen stands: centre in the world, half sizes of its zone (x, z), and its world yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PenPlace {
    pub centre: Vec3,
    pub half: Vec2,
    pub yaw: f32,
}

/// Places one pen at its layout offset, turned by the camp yaw plus the pen's own yaw.
pub fn camp_pen_place(site: &SettlementSite, cfg: &CampLayoutConfigData, kind: PenKind) -> PenPlace {
    let (offset, pen_yaw, half) = match kind {
        PenKind::Stable => (cfg.stable_offset, cfg.stable_yaw, cfg.stable_half),
        PenKind::Kennel => (cfg.kennel_offset, cfg.kennel_yaw, cfg.kennel_half),
    };
    PenPlace {
        centre: site.center + site.local(offset[0], 0.0, offset[1]),
        half: Vec2::new(half[0], half[1]),
        yaw: site.yaw + pen_yaw,
    }
}

/// The stable and kennel prop instances for a camp.
pub fn camp_pen_props(site: &SettlementSite, cfg: &CampLayoutConfigData) -> Vec<PropInstance> {
    [(PenKind::Stable, "camp_stable"), (PenKind::Kennel, "camp_kennel")]
        .into_iter()
        .map(|(kind, model)| {
            let place = camp_pen_place(site, cfg, kind);
            PropInstance::new(model, place.centre, place.yaw, 1.0)
        })
        .collect()
}
